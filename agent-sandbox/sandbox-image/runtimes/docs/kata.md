# Kata Containers

Kata Containers 为每个容器或 Pod 启动一个轻量虚拟机，提供硬件级隔离，同时保持容器的使用方式。

## 安装

```bash
sudo bash install/kata.sh
```

安装优先级：

1. 已存在 `/opt/kata` 时直接复用；
2. 设置 `KATA_VERSION`（例如 `4.2.0`）时从 GitHub Release 下载 `kata-static`；
3. 否则先尝试发行版仓库的 `kata-containers` 包，再查询最新版本。

脚本把 `kata-runtime` 注册到 `/etc/docker/daemon.json`。runtime-rs 通过 `runtimeType` 与 `ConfigPath` 指向 QEMU 配置。

## 验证

```bash
sudo bash verify/kata.sh
docker run --rm --runtime=kata-runtime busybox uname -r
```

## OpenSandbox 配置

```toml
[secure_runtime]
type = "kata"
```

- Docker runtime：`kata-runtime`
- Kubernetes RuntimeClass：`kata-qemu`

## 注意事项

- 需要宿主机开启 VT-x/AMD-V 并暴露 `/dev/kvm`；
- Kubernetes 场景推荐使用 kata-deploy 统一管理 RuntimeClass。
