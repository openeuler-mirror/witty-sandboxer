#!/bin/bash
###############################################################################
# install/cloud-hypervisor.sh
# 安装 Cloud Hypervisor（Rust 实现的轻量 VMM）
#
# Cloud Hypervisor 不是 Docker OCI runtime，而是被下列组件调用：
#   - Conch（conchd 的默认 VMM）
#   - CubeSandbox（MicroVM 后端）
#   - Kata（RuntimeClass kata-clh）
#
# 环境变量：
#   CLOUD_HYPERVISOR_VERSION  指定版本，例如 52.0（不带前缀 v）；
#                             未设置时查询 GitHub 最新 release。
#
# 使用：sudo bash install/cloud-hypervisor.sh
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

version="${CLOUD_HYPERVISOR_VERSION:-}"
if [ -z "${version}" ]; then
  log "查询 Cloud Hypervisor 最新版本"
  version="$(github_latest_version cloud-hypervisor/cloud-hypervisor)" \
    || die "无法查询 Cloud Hypervisor 版本，请显式设置 CLOUD_HYPERVISOR_VERSION"
fi
[ -n "${version}" ] || die "无法确定 Cloud Hypervisor 版本，请设置 CLOUD_HYPERVISOR_VERSION"
info "Cloud Hypervisor 版本：${version}"

case "${arch}" in
  x86_64)  asset="cloud-hypervisor-static" ;;
  aarch64) asset="cloud-hypervisor-static-aarch64" ;;
esac
url="https://github.com/cloud-hypervisor/cloud-hypervisor/releases/download/v${version}/${asset}"
tmpdir="$(mktemp -d)"
trap 'rm -rf "${tmpdir}"' EXIT

log "下载 ${asset}（${arch}）"
download "${url}" "${tmpdir}/cloud-hypervisor"
install -m 0755 "${tmpdir}/cloud-hypervisor" /usr/local/bin/cloud-hypervisor

/usr/local/bin/cloud-hypervisor --version

log "完成。Cloud Hypervisor 已可供 Conch / CubeSandbox / Kata 调用"
info "Conch 需要 Conch 定制版（v52.0-conch），请执行 install/conch.sh"
info "Kata 使用 Cloud Hypervisor 时创建 RuntimeClass kata-clh"
