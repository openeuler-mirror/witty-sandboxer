#!/bin/bash
###############################################################################
# verify/runc.sh
# 检查 runc 安装与 Docker 默认 runtime 状态（只读，不修改系统）
#
# 使用：sudo bash verify/runc.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

log "runc"
if has_cmd runc; then
  report_ok "$(command -v runc)"
  runc --version || true
else
  report_miss "runc；可执行 install/runc.sh 安装"
fi

log "Docker 默认 runtime"
if has_cmd docker && systemctl is-active --quiet docker; then
  report_ok "$(docker info --format '{{.DefaultRuntime}}' 2>/dev/null)"
else
  report_miss "docker 未运行"
fi
