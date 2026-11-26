#!/bin/bash
###############################################################################
# verify/cube-sandbox.sh
# 检查 CubeSandbox 的 CubeShim 安装与 containerd 注册状态（只读，不修改系统）
#
# 使用：sudo bash verify/cube-sandbox.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

log "CubeShim"
if [ -x /usr/local/bin/containerd-shim-cube-rs ]; then
  report_ok "/usr/local/bin/containerd-shim-cube-rs"
else
  report_miss "containerd-shim-cube-rs；可执行 install/cube-sandbox.sh 安装"
fi

log "containerd runtime 'cube'"
config="/etc/containerd/config.toml"
if [ -f "${config}" ] && grep -q 'runtimes\.cube\]' "${config}"; then
  report_ok "${config} 已包含 runtimes.cube"
else
  report_miss "${config} 未注册 runtimes.cube"
fi
systemctl is-active --quiet containerd && report_ok "containerd 运行中" || report_miss "containerd 未运行"

log "KVM"
check_kvm

log "完整部署"
info "Cubelet、host/guest 内核与 guest image 由官方发布包与 CubeMaster 下发"
