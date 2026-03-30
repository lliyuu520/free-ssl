# SSL Admin

按 `Rust + Node + Vue 3 + Element Plus` 组织的 SSL 管理工具骨架，目标覆盖：

- 证书申请
- 证书续签
- 证书配置集中管理
- Web 后台管理界面
- 任务日志与状态跟踪

## 目录结构

```text
backend/   Rust API（Axum）
frontend/  Vue 3 + TypeScript + Element Plus 管理台
data/      本地持久化数据
```

当前默认数据库文件：

- `data/store.db`

## 后端说明

Rust 后端提供这些接口：

- `GET /api/health`
- `GET /api/dashboard`
- `GET /api/certificates`
- `GET /api/certificates/:id`
- `POST /api/certificates`
- `PUT /api/certificates/:id`
- `POST /api/certificates/:id/actions/issue`
- `POST /api/certificates/:id/actions/renew`
- `GET /api/tasks`

当前执行策略：

- `provider_type=self_signed`：先走模拟执行，便于把管理后台流程先打通
- `provider_type=acme_sh`：后端根据表单配置自动生成 `acme.sh` 申请/续签命令
- `provider_type=shell`：执行你在后台录入的 shell 命令，适合接 `acme.sh` / `certbot` / 自定义脚本

`acme_sh` 规则：

- `challenge_type=http`：支持自定义 `webroot_path`
- `challenge_type=dns`：要求填写 `dns_provider`，例如 `dns_ali`、`dns_cf`
- `challenge_type=tls-alpn`：拼接 `--alpn`
- 支持 `acme_server`，例如 `letsencrypt`、`zerossl`
- 支持 `key_algorithm`，可选 `rsa` 或 `ecc`
- 支持 `reload_command`，在 `--install-cert` 阶段注入 `--reloadcmd`
- 优先读取环境变量 `ACME_SH_BIN`
- 如果未设置，会尝试使用 `$HOME/.acme.sh/acme.sh`
- 再找不到时回退为系统中的 `acme.sh`

`acme_sh` 执行流程：

1. `--issue` 或 `--renew`
2. `--install-cert`
3. 如果配置了 `reload_command`，则在安装证书后执行 reload

支持占位符：

- `{primary_domain}`
- `{domains}`
- `{email}`
- `{challenge_type}`
- `{dns_provider}`
- `{acme_server}`
- `{key_algorithm}`
- `{webroot_path}`
- `{reload_command}`
- `{install_dir}`
- `{cert_path}`
- `{key_path}`
- `{fullchain_path}`

## 前端说明

前端使用：

- Vue 3
- TypeScript
- Vue Router
- Element Plus
- Vite

页面包含：

- 控制台概览
- 证书列表
- 证书新增 / 编辑表单
- 后台任务触发入口

## 本地运行

### 1. 前端

```bash
cd "/root/project/free-ssl/frontend"
npm install
npm run dev
```

默认地址：`http://127.0.0.1:5173`

### 2. 后端

```bash
cd "/root/project/free-ssl/backend"
cargo run
```

默认地址：`http://127.0.0.1:3000`

也可以通过环境变量修改：

```bash
export SSL_ADMIN_API_ADDR="0.0.0.0:3000"
export SSL_ADMIN_DB_PATH="../data/store.db"
export ACME_SH_BIN="/root/.acme.sh/acme.sh"
```

## 当前边界

- 后端持久化已切换到 SQLite，当前默认数据库为 `data/store.db`
- Rust 工具链已安装，并已完成一次 `cargo check`
- 当前机器已安装 `acme.sh`，默认可执行文件位于 `/root/.acme.sh/acme.sh`
- 还没有做登录鉴权、多用户、凭据加密、计划任务调度、Nginx/Apache 自动 reload

## 建议下一步

如果你继续让我往生产可用方向推进，我建议按这个顺序做：

1. 增加后台登录鉴权与操作审计
2. 增加定时续签与 Webhook / Nginx reload
3. 增加证书部署目标管理，例如 Nginx / OpenResty / Apache reload
4. 增加到期扫描和批量续签任务
