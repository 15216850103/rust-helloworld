# rust-helloworld

## 目录结构

```text
rust-helloworld/
├── .env.example          # 环境变量示例
├── Cargo.toml            # 依赖与包配置
├── Cargo.lock
├── Dockerfile            # 多阶段镜像构建
├── LICENSE
├── README.md
└── src/
    ├── main.rs           # 程序入口，加载配置并启动服务
    ├── config/           # 配置层（端口等，环境变量 > .env > 默认值）
    │   └── mod.rs
    ├── router/           # 路由层，注册接口与 404 fallback
    │   └── mod.rs
    ├── handler/          # 接口层，处理 HTTP 请求/响应
    │   ├── mod.rs
    │   ├── home.rs       # 首页
    │   ├── health.rs     # 健康检查
    │   └── not_found.rs  # 统一 404
    ├── services/         # 业务层
    │   ├── mod.rs
    │   ├── home.rs
    │   └── health.rs
    └── utils/            # 工具层
        ├── mod.rs
        └── response.rs   # 统一响应体 code / message / data
```

## 运行方式

```bash
# 1. 复制环境变量（可选，默认端口 3000）
cp .env.example .env

# 2. 启动服务
cargo run
```

服务默认监听 `http://0.0.0.0:3000`。

可通过 `.env` 或环境变量修改端口：

```bash
APP_PORT=3000 cargo run
```

环境变量优先级：环境变量 > .env > 默认值

常用接口：

```bash
curl http://127.0.0.1:3000/
curl http://127.0.0.1:3000/health
```

## Docker

```bash
# 构建镜像
docker build -t helloworld .

# 运行容器（映射 3000 端口）
docker run --rm -p 3000:3000 helloworld

# 自定义端口
docker run --rm -e APP_PORT=8080 -p 8080:8080 helloworld
```
