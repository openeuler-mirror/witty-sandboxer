# Copyright 2026 The OpenSandbox Authors.
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

"""Config management commands: init, show, set."""

from __future__ import annotations

import json
import re
from collections.abc import Mapping
from typing import Any

import click

from opensandbox_cli.client import ClientContext
from opensandbox_cli.config import init_config_file, parse_toml_text, resolve_config
from opensandbox_cli.utils import handle_errors, output_option, prepare_output

_TOML_BOOLS = {"true": "true", "false": "false"}


def _toml_literal(raw: str) -> str:
    """把 CLI 传入的字符串转成合法的 TOML 值字面量。

    CLI 参数只有字符串一种形态，因此仅在值无歧义时推断 bool / int / float，
    其余一律按 TOML basic string 加引号并转义（``json.dumps`` 的转义集合与
    TOML basic string 兼容），避免把含 ``"``、``\\``、换行的值直接拼进文档。
    """
    lowered = raw.lower()
    if lowered in _TOML_BOOLS:
        return _TOML_BOOLS[lowered]
    try:
        int(raw, 10)
        return raw
    except ValueError:
        pass
    try:
        float(raw)
        return raw
    except ValueError:
        return json.dumps(raw, ensure_ascii=False)


def _section_bounds(content: str, section: str) -> tuple[int, int] | None:
    """返回 ``[section]`` 表头到下一个表头之间的正文区间。"""
    header = re.compile(r"^\[%s\][ \t]*$" % re.escape(section), re.MULTILINE).search(content)
    if header is None:
        return None
    following = re.search(r"^\[", content[header.end():], re.MULTILINE)
    end = header.end() + following.start() if following else len(content)
    return header.start(), end


def _set_in_section(content: str, section: str, field: str, literal: str) -> str:
    """在指定表内改写 ``field``，保留缩进、行尾注释与其他内容。"""
    bounds = _section_bounds(content, section)
    if bounds is None:
        separator = "" if content.endswith("\n") or not content else "\n"
        return f"{content}{separator}\n[{section}]\n{field} = {literal}\n"

    start, end = bounds
    body = content[start:end]
    field_line = re.compile(r"^([ \t]*%s[ \t]*=[ \t]*)(.*)$" % re.escape(field))
    lines = body.splitlines(keepends=True)
    for index, line in enumerate(lines):
        eol = "\n" if line.endswith("\n") else ""
        match = field_line.match(line.rstrip("\n"))
        if match is None:
            continue
        value_part = match.group(2)
        comment = ""
        hash_index = value_part.find("#")
        # 只有出现在空白之后的 `#` 才是注释，`"with#hash"` 里的不算
        if hash_index > 0 and value_part[hash_index - 1] in " \t":
            comment = " " + value_part[hash_index:]
        lines[index] = f"{match.group(1)}{literal}{comment}{eol}"
        break
    else:
        if lines and not lines[-1].endswith("\n"):
            lines[-1] += "\n"
        lines.append(f"{field} = {literal}\n")

    return content[:start] + "".join(lines) + content[end:]


def _write_config_update(content: str, section: str, field: str, literal: str) -> str:
    """写入前用 TOML 解析器校验结果，拒绝把坏文档落盘。"""
    updated = _set_in_section(content, section, field, literal)
    try:
        parsed = parse_toml_text(updated)
    except Exception as exc:  # noqa: BLE001 - 任何解析失败都必须阻断写入
        raise click.ClickException(f"Refusing to write an invalid TOML config: {exc}") from exc
    expected = parse_toml_text(f"value = {literal}")["value"]
    actual = parsed.get(section, {}).get(field)
    if actual != expected:
        raise click.ClickException(
            f"Failed to update [{section}].{field}: resolved value is {actual!r}, expected {expected!r}"
        )
    return updated


@click.group("config", invoke_without_command=True)
@click.pass_context
def config_group(ctx: click.Context) -> None:
    """⚙️  Manage CLI configuration."""
    if ctx.invoked_subcommand is None:
        click.echo(ctx.get_help())


# ---- init -----------------------------------------------------------------

@config_group.command("init")
@click.option("--force", is_flag=True, default=False, help="Overwrite existing config file.")
@output_option("table", "json", "yaml")
@handle_errors
@click.pass_obj
def config_init(obj: ClientContext, force: bool, output_format: str | None) -> None:
    """Create a default configuration file."""
    output = prepare_output(
        obj, output_format, allowed=("table", "json", "yaml"), fallback="table"
    )

    try:
        path = init_config_file(obj.config_path, force=force)
        output.success(f"Config file created: {path}")
    except FileExistsError as exc:
        output.warning(str(exc))


# ---- show -----------------------------------------------------------------

_SENSITIVE_CONFIG_KEYS = {
    "api_key",
}


def _mask_secret(value: str | None) -> str | None:
    """Mask a secret while keeping enough shape for debugging."""
    if value is None:
        return None
    if len(value) <= 4:
        return "*" * len(value)
    return f"{value[:2]}{'*' * (len(value) - 4)}{value[-2:]}"


def _sanitize_config_for_display(data: Mapping[str, Any]) -> dict[str, Any]:
    """Return a display-safe copy of the resolved config."""
    sanitized: dict[str, Any] = {}
    for key, value in data.items():
        if key in _SENSITIVE_CONFIG_KEYS:
            sanitized[key] = _mask_secret(value if isinstance(value, str) else None)
            continue
        sanitized[key] = value
    return sanitized

@config_group.command("show")
@output_option("table", "json", "yaml")
@click.pass_obj
@handle_errors
def config_show(obj: ClientContext, output_format: str | None) -> None:
    """Show the resolved configuration."""
    prepare_output(obj, output_format, allowed=("table", "json", "yaml"), fallback="table")
    resolved = resolve_config(
        cli_api_key=obj.cli_overrides.get("api_key"),
        cli_domain=obj.cli_overrides.get("domain"),
        cli_protocol=obj.cli_overrides.get("protocol"),
        cli_timeout=obj.cli_overrides.get("request_timeout"),
        cli_use_server_proxy=obj.cli_overrides.get("use_server_proxy"),
        config_path=obj.config_path,
    )
    obj.output.print_dict(
        {
            **_sanitize_config_for_display(resolved),
            "config_path": str(obj.config_path),
            "config_file_exists": obj.config_path.exists(),
        },
        title="Resolved Configuration",
    )


# ---- set ------------------------------------------------------------------

@config_group.command("set")
@click.argument("key")
@click.argument("value")
@output_option("table", "json", "yaml")
@handle_errors
@click.pass_obj
def config_set(
    obj: ClientContext,
    key: str,
    value: str,
    output_format: str | None,
) -> None:
    """Set a configuration value (e.g. 'connection.domain' 'localhost:9090')."""
    prepare_output(obj, output_format, allowed=("table", "json", "yaml"), fallback="table")
    path = obj.config_path
    if not path.exists():
        raise click.ClickException(f"Config file not found: {path}. Run 'osb config init' first.")

    parts = key.split(".", 1)
    if len(parts) != 2 or not parts[0] or not parts[1]:
        raise click.ClickException(
            "Key must be in 'section.field' format (e.g. connection.domain)."
        )
    section, field = parts

    content = path.read_text()
    updated = _write_config_update(content, section, field, _toml_literal(value))
    path.write_text(updated)

    obj.output.success(f"Set {key} = {value}")
