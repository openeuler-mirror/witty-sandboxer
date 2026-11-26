#!/bin/bash
###############################################################################
# verify/gvisor.sh
# 检查 gVisor（runsc）安装与 Docker 注册状态（只读，不修改系统）
#
# 使用：sudo bash verify/gvisor.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

log "gVisor（runsc）"
if [ -x /usr/local/bin/runsc ]; then
  report_ok "/usr/local/bin/runsc"
else
  report_miss "runsc；可执行 install/gvisor.sh 安装"
fi

log "Docker runtime 'runsc'"
if has_cmd docker && systemctl is-active --quiet docker; then
  if docker info --format '{{json .Runtimes}}' 2>/dev/null | grep -q '"runsc"'; then
    report_ok "docker 已注册 runsc"
  else
    report_miss "docker 未注册 runsc"
  fi
else
  report_miss "docker 未运行"
fi
