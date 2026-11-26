# gVisor

gVisor 是用户态内核实现，`runsc` 是 Docker 兼容的 OCI runtime。它在系统调用层隔离容器，不需要 KVM。

## 安装

```bash
sudo bash install/gvisor.sh
```

脚本会从 `storage.googleapis.com/gvisor` 下载最新发布包，校验 sha512 后解压到 `/usr/local/bin`，再执行 `runsc install` 注册 Docker runtime `runsc`。

## 验证

```bash
sudo bash verify/gvisor.sh
docker run --rm --runtime=runsc hello-world
```

## OpenSandbox 配置

```toml
[secure_runtime]
type = "gvisor"
```

- Docker runtime：`runsc`
- Kubernetes RuntimeClass：`gvisor`（handler 指向 runsc）

## 注意事项

- 发布包中的 `gvisor-bin/` 必须与 `runsc` 位于同一目录，移动 `runsc` 时需一并移动；
- gVisor 与 egress sidecar 的 iptables DNS 重定向不兼容，配置 `network_policy` 时会被拒绝。
