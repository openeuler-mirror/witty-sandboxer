#!/bin/bash
###############################################################################
# install/crun.sh
# 安装 crun（轻量 C 实现的 OCI runtime），并注册为 Docker runtime
#
# crun 常作为 runc 的替代基线，启动更快、内存占用更低。
#
# 使用：sudo bash install/crun.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"
# shellcheck source=../lib/docker.sh
source "${SCRIPT_DIR}/../lib/docker.sh"

require_root

log "从发行版仓库安装 crun"
install_pkgs crun

crun_bin="$(command -v crun || true)"
[ -n "${crun_bin}" ] || die "安装后仍未找到 crun"
"${crun_bin}" --version

log "注册 Docker runtime 'crun'"
register_docker_runtime crun "{\"path\": \"${crun_bin}\"}"

log "完成。验证：docker run --rm --runtime=crun hello-world"
