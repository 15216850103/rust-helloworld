APP_NAME      ?= helloworld
APP_PORT      ?= 3000
DOCKER_IMAGE  ?= $(APP_NAME)
DOCKER_PORT   ?= $(APP_PORT)

.PHONY: help env run build release check test clean \
	docker-build docker-run docker-stop

help:
	@echo "可用命令:"
	@echo "  make env           复制 .env.example 为 .env"
	@echo "  make run           开发模式启动 (cargo run)"
	@echo "  make build         debug 编译"
	@echo "  make release       release 编译"
	@echo "  make check         cargo check"
	@echo "  make test          运行测试"
	@echo "  make clean         清理构建产物"
	@echo "  make docker-build  构建 Docker 镜像"
	@echo "  make docker-run    运行 Docker 容器"
	@echo "  make docker-stop   停止 Docker 容器"

env:
	@test -f .env || cp .env.example .env
	@echo ".env ready"

run: env
	APP_PORT=$(APP_PORT) cargo run

build:
	cargo build

release:
	cargo build --release

check:
	cargo check

test:
	cargo test

clean:
	cargo clean

docker-build:
	docker build -t $(DOCKER_IMAGE) .

docker-run: docker-build
	docker run --rm --name $(APP_NAME) \
		-e APP_PORT=$(DOCKER_PORT) \
		-p $(DOCKER_PORT):$(DOCKER_PORT) \
		$(DOCKER_IMAGE)

docker-stop:
	-docker stop $(APP_NAME)
