# Conch

Conch 是基于 Cloud Hypervisor 的沙箱服务，通过 CLI / Python SDK 创建和管理沙箱。它不是 Docker OCI runtime，前台服务名为 `conchd`。

## 安装

```bash
sudo bash install/conch.sh
```

脚本会：

1. 安装 Conch 定制版 Cloud Hypervisor（`v52.0-conch`）到 `/usr/local/bin`；
2. 安装 CNI 插件（`containernetworking-plugins` 或官方 release）；
3. `dnf install conch`，加载 `erofs`、`vhost_vsock` 内核模块；
4. `systemctl enable --now conchd`。

## 验证

```bash
sudo bash verify/conch.sh
systemctl status conchd
```

## 运行条件

- 主机存在可用的 IPv4 默认路由，否则网络池初始化失败；
- `/dev/kvm` 与 `/dev/vhost-vsock` 可用；
- `mkfs.erofs` 支持 `--fsalignblks`（erofs-utils 1.9+）；
- CNI 插件 `bridge`、`host-local` 位于 `/usr/libexec/cni`。

## 注意事项

- `conchd` 重启不会接管已有 Sandbox 与 VMM 进程，重启前请先删除活跃 Sandbox；
- 配置文件为 `/etc/conch/config.yaml`，日志写入 journald。
