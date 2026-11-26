#!/bin/bash
###############################################################################
# install/gvisor.sh
# 安装 gVisor（runsc），并注册为 Docker OCI runtime
#
# 对应 OpenSandbox 配置：secure_runtime.type = "gvisor"
#   Docker     → runtime 名 runsc
#   Kubernetes → RuntimeClass 名 gvisor
#
# 使用：sudo bash install/gvisor.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"
# shellcheck source=../lib/net.sh
source "${SCRIPT_DIR}/../lib/net.sh"

require_root
arch="$(detect_arch)"

install_pkgs curl tar
has_cmd zstd || install_pkgs zstd

log "[1/2] 下载 gVisor 最新发布包（${arch}）"
base="https://storage.googleapis.com/gvisor/releases/release/latest/${arch}"
tmpdir="$(mktemp -d)"
trap 'rm -rf "${tmpdir}"' EXIT

download "${base}/gvisor.tar.zstd" "${tmpdir}/gvisor.tar.zstd"
download "${base}/gvisor.tar.zstd.sha512" "${tmpdir}/gvisor.tar.zstd.sha512"

info "校验 sha512"
( cd "${tmpdir}" && sha512sum -c gvisor.tar.zstd.sha512 )

info "解压到 /usr/local/bin（含 runsc、containerd-shim-runsc-v1 与 gvisor-bin/）"
tar --zstd -xf "${tmpdir}/gvisor.tar.zstd" -C /usr/local/bin

log "[2/2] 注册 Docker runtime 'runsc' 并重启 docker"
/usr/local/bin/runsc install
systemctl restart docker 2>/dev/null || warn "docker 未运行，启动时会加载 runsc"

log "完成。验证：docker run --rm --runtime=runsc hello-world"
info "Kubernetes 场景需创建名为 gvisor 的 RuntimeClass，handler 指向 runsc"
