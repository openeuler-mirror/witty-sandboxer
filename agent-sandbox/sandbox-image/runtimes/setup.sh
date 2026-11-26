#!/bin/bash
###############################################################################
# setup.sh
# 沙箱安全运行时统一安装入口：按名称分发到 install/ 下对应脚本
#
# 使用：sudo bash setup.sh <runtime>
#   不带参数时打印支持的运行时列表。
###############################################################################

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

usage() {
  cat <<'EOF'
用法：sudo bash setup.sh <runtime>

支持的运行时：
  gvisor             gVisor（runsc，Docker OCI runtime）
  kata               Kata Containers（MicroVM，Docker / Kubernetes）
  firecracker        Firecracker（配合 Kata 的 kata-fc RuntimeClass）
  cloud-hypervisor   Cloud Hypervisor（Conch / CubeSandbox / Kata 的 VMM）
  conch              Conch（基于 Cloud Hypervisor 的沙箱服务 conchd）
  cube-sandbox       CubeSandbox（CubeShim containerd shim）
  crun               crun（轻量 OCI runtime）
  runc               runc（OCI 参考实现，Docker 默认 runtime）

安装完成后可执行 verify/<runtime>.sh 检查状态，
端到端验证可执行 smoke/<runtime>.sh。
EOF
}

[ $# -eq 1 ] || { usage; exit 1; }

case "$1" in
  gvisor)           exec bash "${SCRIPT_DIR}/install/gvisor.sh" ;;
  kata)             exec bash "${SCRIPT_DIR}/install/kata.sh" ;;
  firecracker)      exec bash "${SCRIPT_DIR}/install/firecracker.sh" ;;
  cloud-hypervisor) exec bash "${SCRIPT_DIR}/install/cloud-hypervisor.sh" ;;
  conch)            exec bash "${SCRIPT_DIR}/install/conch.sh" ;;
  cube-sandbox)     exec bash "${SCRIPT_DIR}/install/cube-sandbox.sh" ;;
  crun)             exec bash "${SCRIPT_DIR}/install/crun.sh" ;;
  runc)             exec bash "${SCRIPT_DIR}/install/runc.sh" ;;
  -h|--help)        usage ;;
  *) echo "未知运行时：$1" >&2; usage; exit 1 ;;
esac
