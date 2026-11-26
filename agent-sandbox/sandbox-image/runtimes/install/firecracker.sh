#!/bin/bash
###############################################################################
# install/firecracker.sh
# 安装 Firecracker 与 jailer（轻量 MicroVM VMM）
#
# Firecracker 本身不是 Docker OCI runtime，而是作为 Kata 的 VMM 使用：
#   对应 OpenSandbox 配置：secure_runtime.type = "firecracker"
#   Kubernetes → RuntimeClass 名 kata-fc（仅 Kubernetes 支持）
#
# 环境变量：
#   FIRECRACKER_VERSION  指定版本，例如 1.13.1（不带前缀 v）；
#                        未设置时查询 GitHub 最新 release。
#
# 使用：sudo bash install/firecracker.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"
# shellcheck source=../lib/net.sh
source "${SCRIPT_DIR}/../lib/net.sh"

require_root
check_kvm

arch="$(detect_arch)"
install_pkgs curl tar

version="${FIRECRACKER_VERSION:-}"
if [ -z "${version}" ]; then
  log "查询 Firecracker 最新版本"
  version="$(github_latest_version firecracker-microvm/firecracker)" \
    || die "无法查询 Firecracker 版本，请显式设置 FIRECRACKER_VERSION"
fi
[ -n "${version}" ] || die "无法确定 Firecracker 版本，请设置 FIRECRACKER_VERSION"
info "Firecracker 版本：${version}"

tgz="firecracker-v${version}-${arch}.tgz"
url="https://github.com/firecracker-microvm/firecracker/releases/download/v${version}/${tgz}"
tmpdir="$(mktemp -d)"
trap 'rm -rf "${tmpdir}"' EXIT

log "下载 Firecracker ${version}（${arch}）"
download "${url}" "${tmpdir}/${tgz}"
tar -xzf "${tmpdir}/${tgz}" -C "${tmpdir}"

fc_bin="${tmpdir}/firecracker-v${version}-${arch}"
jailer_bin="${tmpdir}/jailer-v${version}-${arch}"
[ -f "${fc_bin}" ] || die "发布包中未找到 firecracker 可执行文件"

log "安装到 /usr/local/bin"
install -m 0755 "${fc_bin}" /usr/local/bin/firecracker
if [ -f "${jailer_bin}" ]; then
  install -m 0755 "${jailer_bin}" /usr/local/bin/jailer
fi
/usr/local/bin/firecracker --version

log "完成。Firecracker 由 Kata 调用："
info "1) 先执行 install/kata.sh 安装 Kata；"
info "2) Kubernetes 上创建 RuntimeClass kata-fc（handler 使用 Kata 的 fc 配置）；"
info "3) OpenSandbox 配置 secure_runtime.type = \"firecracker\"，k8s_runtime_class = \"kata-fc\""
