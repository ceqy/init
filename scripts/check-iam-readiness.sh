#!/bin/bash
# IAM 服务启动前检查脚本

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

print_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[✓]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[!]${NC} $1"
}

print_error() {
    echo -e "${RED}[✗]${NC} $1"
}

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  IAM 服务启动前检查"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

ISSUES=0

# 1. 检查配置文件
print_info "检查配置文件..."

if [ -f "config/shared.toml" ]; then
    print_success "config/shared.toml 存在"
else
    print_error "config/shared.toml 不存在"
    ISSUES=$((ISSUES + 1))
fi

if [ -f "config/local.toml" ]; then
    print_success "config/local.toml 存在"
else
    print_error "config/local.toml 不存在"
    ISSUES=$((ISSUES + 1))
fi

for service in iam-tenant iam-identity iam-access; do
    if [ -f "config/services/${service}.toml" ]; then
        print_success "config/services/${service}.toml 存在"
    else
        print_error "config/services/${service}.toml 不存在"
        ISSUES=$((ISSUES + 1))
    fi
done

echo ""

# 2. 检查服务编译
print_info "检查服务编译状态..."

for service in iam-tenant iam-identity iam-access; do
    if cargo check -p $service > /dev/null 2>&1; then
        print_success "$service 编译通过"
    else
        print_error "$service 编译失败"
        ISSUES=$((ISSUES + 1))
    fi
done

echo ""

# 3. 检查 PostgreSQL 连接
print_info "检查 PostgreSQL..."

DB_URL=$(grep -A 1 '^\[database\]' config/shared.toml | grep 'url' | cut -d'"' -f2)
print_info "数据库 URL: $DB_URL"

print_warning "请确保 PostgreSQL 已启动并可连接"
print_info "需要的数据库: erp"
print_info "如果数据库不存在，请先创建"

echo ""

# 4. 检查 Redis 连接
print_info "检查 Redis..."

REDIS_URL=$(grep -A 1 '^\[redis\]' config/shared.toml | grep 'url' | cut -d'"' -f2)
print_info "Redis URL: $REDIS_URL"

print_warning "请确保 Redis 已启动并可连接"

echo ""

# 5. 检查端口占用
print_info "检查端口占用..."

PORTS=(50051 50052 50053)
SERVICES=("iam-identity" "iam-access" "iam-tenant")

for i in "${!PORTS[@]}"; do
    port=${PORTS[$i]}
    service=${SERVICES[$i]}
    
    if lsof -Pi :$port -sTCP:LISTEN -t > /dev/null 2>&1; then
        print_warning "端口 $port ($service) 已被占用"
        pid=$(lsof -ti:$port)
        print_info "占用进程 PID: $pid"
        ISSUES=$((ISSUES + 1))
    else
        print_success "端口 $port ($service) 空闲"
    fi
done

echo ""

# 6. 检查数据库迁移
print_info "检查数据库迁移..."

for service in iam-tenant iam-identity iam-access; do
    migration_dir="services/$service/migrations"
    if [ -d "$migration_dir" ]; then
        count=$(find "$migration_dir" -name "*.sql" | wc -l | tr -d ' ')
        print_success "$service 有 $count 个迁移文件"
    else
        print_warning "$service 没有迁移目录"
    fi
done

echo ""

# 总结
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if [ $ISSUES -eq 0 ]; then
    print_success "所有检查通过！可以启动服务"
    echo ""
    echo "启动命令:"
    echo "  方式 1: ./scripts/start-iam-services.sh"
    echo "  方式 2: cargo run -p iam-tenant"
    echo "          cargo run -p iam-identity"
    echo "          cargo run -p iam-access"
else
    print_error "发现 $ISSUES 个问题，请先解决"
    echo ""
    echo "常见解决方案:"
    echo "  1. 启动 PostgreSQL"
    echo "  2. 创建数据库: psql -h localhost -U postgres -c 'CREATE DATABASE erp;'"
    echo "  3. 启动 Redis: redis-server"
    echo "  4. 释放占用端口: kill <PID>"
fi
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

exit $ISSUES
