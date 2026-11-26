#!/bin/bash
###############################################################################
# smoke/kata.sh
# Kata Containers 端到端冒烟：用 kata-runtime 运行一个容器并打印 guest 内核
#
# 使用：sudo bash smoke/kata.sh
###############################################################################

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../lib/common.sh
source "${SCRIPT_DIR}/../lib/common.sh"

require_root
check_kvm
has_cmd docker || die "未安装 docker，请先执行 docker/setup-docker.sh"
systemctl is-active --quiet docker || die "docker 未运行"

log "docker run --rm --runtime=kata-runtime busybox uname -r"
docker run --rm --runtime=kata-runtime busybox uname -r

log "Kata 冒烟测试通过（输出的内核版本应为 guest 内核）"
