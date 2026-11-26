#!/bin/bash
###############################################################################
# smoke/cube-sandbox.sh
# CubeSandbox 冒烟：校验 CubeShim、containerd runtime 注册与 containerd 状态
#
# 使用：sudo bash smoke/cube-sandbox.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

require_root
check_kvm

[ -x /usr/local/bin/containerd-shim-cube-rs ] || die "未找到 containerd-shim-cube-rs，请先执行 install/cube-sandbox.sh"

log "containerd 状态"
systemctl is-active --quiet containerd || die "containerd 未运行"

log "检查 cube runtime 注册"
grep -q 'runtimes\.cube\]' /etc/containerd/config.toml \
  || die "/etc/containerd/config.toml 未注册 runtimes.cube"

if has_cmd ctr; then
  log "ctr 版本"
  ctr version
fi

log "CubeSandbox 冒烟测试通过"
info "启动实际沙箱需要 Cubelet 与 guest image，由 CubeMaster 下发"
