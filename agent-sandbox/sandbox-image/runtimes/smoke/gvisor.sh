#!/bin/bash
###############################################################################
# smoke/gvisor.sh
# gVisor 端到端冒烟：用 runsc 运行一个容器
#
# 使用：sudo bash smoke/gvisor.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

require_root
has_cmd docker || die "未安装 docker，请先执行 docker/setup-docker.sh"
systemctl is-active --quiet docker || die "docker 未运行"

log "docker run --rm --runtime=runsc hello-world"
docker run --rm --runtime=runsc hello-world

log "gVisor 冒烟测试通过"
