#!/bin/bash
###############################################################################
# verify/crun.sh
# 检查 crun 安装与 Docker 注册状态（只读，不修改系统）
#
# 使用：sudo bash verify/crun.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

log "crun"
if has_cmd crun; then
  report_ok "$(command -v crun)"
  crun --version || true
else
  report_miss "crun；可执行 install/crun.sh 安装"
fi

log "Docker runtime 'crun'"
if has_cmd docker && systemctl is-active --quiet docker; then
  if docker info --format '{{json .Runtimes}}' 2>/dev/null | grep -q '"crun"'; then
    report_ok "docker 已注册 crun"
  else
    report_miss "docker 未注册 crun"
  fi
else
  report_miss "docker 未运行"
fi
