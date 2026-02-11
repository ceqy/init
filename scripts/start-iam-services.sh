#!/bin/bash
# IAM 服务启动脚本（纯 TOML 配置）

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# 打印带颜色的消息
print_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# 检查命令是否存在
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# 检查端口是否被占用
check_port() {
    local port=$1
    if lsof -Pi :$port -sTCP:LISTEN -t >/dev/null 2>&1; then
        return 0  # 端口被占用
    else
        return 1  # 端口空闲
    fi
}

# 等待端口可用
wait_for_port() {
    local port=$1
    local service=$2
    local max_wait=30
    local count=0

    print_info "等待 $service 启动（端口 $port）..."
    
    while [ $count -lt $max_wait ]; do
        if check_port $port; then
            print_success "$service 已启动"
            return 0
        fi
        sleep 1
        count=$((count + 1))
    done
    
    print_error "$service 启动超时"
    return 1
}

# 检查健康端点
check_health() {
    local port=$1
    local service=$2
    
    if curl -s http://localhost:$port/health > /dev/null 2>&1; then
        print_success "$service 健康检查通过"
        return 0
    else
        print_warning "$service 健康检查失败"
        return 1
    fi
}

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  IAM 服务启动脚本"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# 步骤 1: 检查必要工具
print_info "检查必要工具..."

if ! command_exists cargo; then
    print_error "cargo 未安装，请先安装 Rust"
    exit 1
fi

if ! command_exists psql; then
    print_warning "psql 未安装，无法验证数据库连接"
fi

if ! command_exists redis-cli; then
    print_warning "redis-cli 未安装，无法验证 Redis 连接"
fi

print_success "工具检查完成"
echo ""

# 步骤 2: 检查基础设施
print_info "检查基础设施..."

print_warning "请确保以下服务已启动："
print_info "  - PostgreSQL (localhost:5432)"
print_info "  - Redis (localhost:6379)"
print_info "  - 数据库 'erp' 已创建"

echo ""

# 步骤 3: 检查端口占用
print_info "检查端口占用..."

PORTS=(50051 50052 50053)
SERVICES=("iam-identity" "iam-access" "iam-tenant")

for i in "${!PORTS[@]}"; do
    port=${PORTS[$i]}
    service=${SERVICES[$i]}
    
    if check_port $port; then
        print_warning "端口 $port ($service) 已被占用"
        read -p "是否杀死占用进程？(y/n) " -n 1 -r
        echo
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            pid=$(lsof -ti:$port)
            kill -9 $pid 2>/dev/null || true
            print_success "已杀死进程 $pid"
        else
            print_error "请手动释放端口 $port"
            exit 1
        fi
    fi
done

print_success "端口检查完成"
echo ""

# 步骤 4: 运行数据库迁移
print_info "运行数据库迁移..."

for service in "${SERVICES[@]}"; do
    print_info "迁移 $service..."
    
    if [ -f "./scripts/migrate-database.sh" ]; then
        ./scripts/migrate-database.sh $service || {
            print_error "$service 迁移失败"
            exit 1
        }
    else
        # 使用 sqlx-cli
        cd services/$service
        sqlx migrate run --database-url "postgres://postgres:postgres@localhost:5432/erp" || {
            print_error "$service 迁移失败"
            exit 1
        }
        cd ../..
    fi
    
    print_success "$service 迁移完成"
done

echo ""

# 步骤 5: 编译服务
print_info "编译服务..."

cargo build --release -p iam-tenant -p iam-identity -p iam-access || {
    print_error "编译失败"
    exit 1
}

print_success "编译完成"
echo ""

# 步骤 6: 启动服务
print_info "启动服务..."

# 创建日志目录
mkdir -p logs

# 启动 iam-tenant
print_info "启动 iam-tenant (端口 50053)..."
./target/release/iam-tenant > logs/iam-tenant.log 2>&1 &
TENANT_PID=$!
echo $TENANT_PID > logs/iam-tenant.pid

# 等待启动
wait_for_port 50053 "iam-tenant" || exit 1
sleep 2
check_health 51053 "iam-tenant"

# 启动 iam-identity
print_info "启动 iam-identity (端口 50051)..."
./target/release/iam-identity > logs/iam-identity.log 2>&1 &
IDENTITY_PID=$!
echo $IDENTITY_PID > logs/iam-identity.pid

# 等待启动
wait_for_port 50051 "iam-identity" || exit 1
sleep 2
check_health 51051 "iam-identity"

# 启动 iam-access
print_info "启动 iam-access (端口 50052)..."
./target/release/iam-access > logs/iam-access.log 2>&1 &
ACCESS_PID=$!
echo $ACCESS_PID > logs/iam-access.pid

# 等待启动
wait_for_port 50052 "iam-access" || exit 1
sleep 2
check_health 51052 "iam-access"

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
print_success "所有 IAM 服务已启动！"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# 显示服务信息
echo "服务信息:"
echo "┌─────────────────┬──────────┬──────────────┬─────────┐"
echo "│ 服务            │ gRPC端口 │ 健康检查端口 │ PID     │"
echo "├─────────────────┼──────────┼──────────────┼─────────┤"
printf "│ %-15s │ %-8s │ %-12s │ %-7s │\n" "iam-tenant" "50053" "51053" "$TENANT_PID"
printf "│ %-15s │ %-8s │ %-12s │ %-7s │\n" "iam-identity" "50051" "51051" "$IDENTITY_PID"
printf "│ %-15s │ %-8s │ %-12s │ %-7s │\n" "iam-access" "50052" "51052" "$ACCESS_PID"
echo "└─────────────────┴──────────┴──────────────┴─────────┘"
echo ""

echo "日志文件:"
echo "  - logs/iam-tenant.log"
echo "  - logs/iam-identity.log"
echo "  - logs/iam-access.log"
echo ""

echo "健康检查:"
echo "  curl http://localhost:51051/health  # iam-identity"
echo "  curl http://localhost:51052/health  # iam-access"
echo "  curl http://localhost:51053/health  # iam-tenant"
echo ""

echo "停止服务:"
echo "  ./scripts/stop-iam-services.sh"
echo "  或者: kill $TENANT_PID $IDENTITY_PID $ACCESS_PID"
echo ""

print_success "启动完成！"
