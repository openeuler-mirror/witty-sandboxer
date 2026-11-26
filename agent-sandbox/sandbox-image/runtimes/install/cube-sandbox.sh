#!/bin/bash
###############################################################################
# install/cube-sandbox.sh
# 安装 CubeSandbox 的 containerd shim（CubeShim）
#
# CubeSandbox 以 Kubernetes 为部署形态：CubeMaster / Cubelet / CubeShim 等组件
# 由官方发布包提供。本脚本在节点上完成最小可用的一步：
#   1. 安装 containerd-shim-cube-rs 与 cube-runtime 到 /usr/local/bin；
#   2. 向 /etc/containerd/config.toml 注册 containerd runtime "cube"。
#
# 前置条件：已解压 CubeSandbox 发布包，且包含 cube-shim 的 bin 目录。
# 环境变量：
#   CUBE_SHIM_DIR  cube-shim 的 bin 目录
#                  （默认 /usr/local/services/cubetoolbox/.staged-cube-shim/bin）
#
# 使用：sudo bash install/cube-sandbox.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"
# shellcheck source=../lib/containerd.sh
source "${SCRIPT_DIR}/../lib/containerd.sh"

require_root
check_kvm

src_dir="${CUBE_SHIM_DIR:-/usr/local/services/cubetoolbox/.staged-cube-shim/bin}"
shim="${src_dir}/containerd-shim-cube-rs"

[ -x "${shim}" ] || die "未找到 ${shim}；请先解压 CubeSandbox 发布包并用 CUBE_SHIM_DIR 指向 cube-shim 的 bin 目录"

log "[1/2] 安装 CubeShim"
install -m 0755 "${shim}" /usr/local/bin/containerd-shim-cube-rs
if [ -x "${src_dir}/cube-runtime" ]; then
  install -m 0755 "${src_dir}/cube-runtime" /usr/local/bin/cube-runtime
fi

log "[2/2] 注册 containerd runtime 'cube'"
register_containerd_runtime cube io.containerd.cube.v2

log "完成。可用 ctr 验证：ctr run --runtime io.containerd.cube.v2 ..."
info "CubeSandbox 还需要 Cubelet、host/guest 内核与 guest image，由官方发布包与 CubeMaster 下发"
info "Kubernetes 侧对应 RuntimeClass cube（detail 由 CubeMaster 提供）"
