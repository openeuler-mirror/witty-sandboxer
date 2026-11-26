# runc

runc 是 OCI runtime 的参考实现，也是 Docker 的默认 runtime。这里保留它作为基线，便于对比其他隔离运行时。

## 安装

```bash
sudo bash install/runc.sh
```

脚本从发行版仓库安装 `runc`；通常 Docker 已自带，无需重复注册。

## 验证

```bash
sudo bash verify/runc.sh
sudo bash smoke/runc.sh
```

## 注意事项

- runc 仅提供命名空间级隔离，安全边界弱于 gVisor / Kata / Firecracker；
- 若发行版同时提供 `docker-runc`，请确认 `docker info` 中的默认 runtime 指向预期二进制。
