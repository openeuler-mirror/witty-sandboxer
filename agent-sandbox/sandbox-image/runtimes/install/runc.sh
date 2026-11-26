#!/bin/bash
###############################################################################
# install/runc.sh
# 安装 runc（OCI 参考实现，Docker 默认 runtime 的基线）
#
# 使用：sudo bash install/runc.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

require_root

log "从发行版仓库安装 runc"
install_pkgs runc

runc_bin="$(command -v runc || true)"
[ -n "${runc_bin}" ] || die "安装后仍未找到 runc"
"${runc_bin}" --version

log "完成。runc 通常已是 Docker 默认 runtime，验证：docker run --rm --runtime=runc hello-world"
