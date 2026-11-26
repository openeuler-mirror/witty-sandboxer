# crun

crun 是 C 实现的轻量 OCI runtime，可作为 runc 的替代，启动更快、内存占用更低，常用于下沉容器启动开销。

## 安装

```bash
sudo bash install/crun.sh
```

脚本从发行版仓库安装 `crun`，并注册 Docker runtime `crun`。

## 验证

```bash
sudo bash verify/crun.sh
sudo bash smoke/crun.sh
```

## Docker 配置

`/etc/docker/daemon.json` 中会新增：

```json
{
  "runtimes": {
    "crun": { "path": "/usr/bin/crun" }
  }
}
```

## 注意事项

- crun 只提供 OCI 隔离，不提供内核级隔离，安全边界与 runc 相同；
- 与 gVisor / Kata 可以共存，按容器选择 `--runtime` 即可。
