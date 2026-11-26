#!/bin/bash
###############################################################################
# lib/docker.sh
# 向 /etc/docker/daemon.json 注册 Docker OCI runtime
#
# 需先 source lib/common.sh（使用 warn / require_cmd / has_cmd）。
###############################################################################

# 幂等写入 daemon.json 的 runtimes.<name> 条目，并重启 docker。
# 用法：register_docker_runtime <名称> '<JSON 对象>'
#   register_docker_runtime runsc '{"path":"/usr/local/bin/runsc"}'
#   register_docker_runtime kata-runtime '{"runtimeType":"/opt/kata/runtime-rs/bin/containerd-shim-kata-v2"}'
register_docker_runtime() {
  local name="$1" entry="$2" daemon_json="/etc/docker/daemon.json"
  require_cmd python3
  mkdir -p /etc/docker
  python3 - "${name}" "${entry}" "${daemon_json}" <<'PY'
import json, os, sys, tempfile

name, entry_json, path = sys.argv[1], sys.argv[2], sys.argv[3]
entry = json.loads(entry_json)
if os.path.exists(path):
    with open(path, "r", encoding="utf-8") as f:
        text = f.read().strip()
    data = json.loads(text) if text else {}
else:
    data = {}
data.setdefault("runtimes", {})[name] = entry
fd, tmp = tempfile.mkstemp(dir=os.path.dirname(path) or ".")
with os.fdopen(fd, "w", encoding="utf-8") as f:
    json.dump(data, f, indent=2, ensure_ascii=False)
    f.write("\n")
os.replace(tmp, path)
print(f"    已写入 {path}：runtimes.{name} = {json.dumps(entry, ensure_ascii=False)}")
PY
  if has_cmd systemctl; then
    systemctl restart docker 2>/dev/null || warn "docker 未运行，启动时会加载新的 runtime"
  fi
}
