#!/bin/bash
# 测试远程开发服务器连接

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

SERVER="10.0.0.10"
ISSUES=0

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  远程服务器连接测试"
echo "  服务器: $SERVER"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# 1. 测试基本网络连接
print_info "测试基本网络连接..."
if ping -c 3 -W 2 $SERVER > /dev/null 2>&1; then
    print_success "服务器 $SERVER 可达"
else
    print_error "服务器 $SERVER 不可达"
    print_warning "请检查网络连接或 VPN"
    ISSUES=$((ISSUES + 1))
fi
echo ""

# 2. 测试 PostgreSQL 端口
print_info "测试 PostgreSQL (5432)..."
if nc -z -w 2 $SERVER 5432 2>/dev/null; then
    print_success "PostgreSQL 端口 5432 可访问"
else
    print_error "PostgreSQL 端口 5432 不可访问"
    ISSUES=$((ISSUES + 1))
fi

# 3. 测试 Redis 端口
print_info "测试 Redis (6379)..."
if nc -z -w 2 $SERVER 6379 2>/dev/null; then
    print_success "Redis 端口 6379 可访问"
else
    print_error "Redis 端口 6379 不可访问"
    ISSUES=$((ISSUES + 1))
fi

# 4. 测试 Etcd 端口
print_info "测试 Etcd (2379)..."
if nc -z -w 2 $SERVER 2379 2>/dev/null; then
    print_success "Etcd 端口 2379 可访问"
else
    print_warning "Etcd 端口 2379 不可访问（可选服务）"
fi

# 5. 测试 Kafka 端口
print_info "测试 Kafka (9092)..."
if nc -z -w 2 $SERVER 9092 2>/dev/null; then
    print_success "Kafka 端口 9092 可访问"
else
    print_warning "Kafka 端口 9092 不可访问（可选服务）"
fi

# 6. 测试 ClickHouse 端口
print_info "测试 ClickHouse (8123)..."
if nc -z -w 2 $SERVER 8123 2>/dev/null; then
    print_success "ClickHouse 端口 8123 可访问"
else
    print_warning "ClickHouse 端口 8123 不可访问（可选服务）"
fi

# 7. 测试 Elasticsearch 端口
print_info "测试 Elasticsearch (10008)..."
if nc -z -w 2 $SERVER 10008 2>/dev/null; then
    print_success "Elasticsearch 端口 10008 可访问"
else
    print_warning "Elasticsearch 端口 10008 不可访问（可选服务）"
fi

# 8. 测试 MinIO 端口
print_info "测试 MinIO (10016)..."
if nc -z -w 2 $SERVER 10016 2>/dev/null; then
    print_success "MinIO 端口 10016 可访问"
else
    print_warning "MinIO 端口 10016 不可访问（可选服务）"
fi

# 9. 测试 RabbitMQ 端口
print_info "测试 RabbitMQ (5672)..."
if nc -z -w 2 $SERVER 5672 2>/dev/null; then
    print_success "RabbitMQ 端口 5672 可访问"
else
    print_warning "RabbitMQ 端口 5672 不可访问（可选服务）"
fi

# 10. 测试 Jaeger OTLP 端口
print_info "测试 Jaeger OTLP (4317)..."
if nc -z -w 2 $SERVER 4317 2>/dev/null; then
    print_success "Jaeger OTLP 端口 4317 可访问"
else
    print_warning "Jaeger OTLP 端口 4317 不可访问（可选服务）"
fi

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

if [ $ISSUES -eq 0 ]; then
    print_success "所有必需服务端口可访问！"
    echo ""
    echo "下一步:"
    echo "  1. 运行准备检查: ./scripts/check-iam-readiness.sh"
    echo "  2. 运行数据库迁移: ./scripts/migrate-database.sh iam-identity"
    echo "  3. 启动服务: ./scripts/start-iam-services.sh"
else
    print_error "发现 $ISSUES 个必需服务连接问题"
    echo ""
    echo "解决方案:"
    echo "  1. 检查网络连接"
    echo "  2. 确认 VPN 已连接（如果需要）"
    echo "  3. 检查防火墙规则"
    echo "  4. 确认服务器 $SERVER 上的服务已启动"
fi

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

exit $ISSUES
