#!/bin/bash
# 检查所有 IAM 服务的详细状态

set -e

echo "=========================================="
echo "IAM 服务状态检查"
echo "=========================================="
echo ""

# 颜色定义
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 检查服务进程
echo "1. 检查服务进程"
echo "----------------------------------------"
for service in iam-tenant iam-identity iam-access; do
    if ps aux | grep -v grep | grep "$service" > /dev/null; then
        echo -e "${GREEN}✓${NC} $service 正在运行"
        pid=$(ps aux | grep -v grep | grep "$service" | awk '{print $2}' | head -1)
        echo "  PID: $pid"
    else
        echo -e "${RED}✗${NC} $service 未运行"
    fi
done
echo ""

# 检查健康状态
echo "2. 检查健康状态 (/health)"
echo "----------------------------------------"
for port in 51053:iam-tenant 51051:iam-identity 51052:iam-access; do
    IFS=':' read -r p name <<< "$port"
    status=$(curl -s http://localhost:$p/health | jq -r '.status' 2>/dev/null || echo "无响应")
    if [ "$status" = "healthy" ]; then
        echo -e "${GREEN}✓${NC} $name (port $p): $status"
    else
        echo -e "${RED}✗${NC} $name (port $p): $status"
    fi
done
echo ""

# 检查就绪状态
echo "3. 检查就绪状态 (/ready)"
echo "----------------------------------------"
for port in 51053:iam-tenant 51051:iam-identity 51052:iam-access; do
    IFS=':' read -r p name <<< "$port"
    echo "$name (port $p):"
    
    response=$(curl -s http://localhost:$p/ready)
    status=$(echo "$response" | jq -r '.status' 2>/dev/null || echo "无响应")
    
    if [ "$status" = "healthy" ]; then
        echo -e "  总体状态: ${GREEN}✓ $status${NC}"
    else
        echo -e "  总体状态: ${YELLOW}⚠ $status${NC}"
    fi
    
    # 显示各组件状态
    echo "$response" | jq -r '.checks[] | "  - \(.name): \(.status) \(if .message then "(\(.message))" else "" end)"' 2>/dev/null || echo "  无法解析响应"
    echo ""
done

# 检查 gRPC 端口
echo "4. 检查 gRPC 端口"
echo "----------------------------------------"
for port in 50053:iam-tenant 50051:iam-identity 50052:iam-access; do
    IFS=':' read -r p name <<< "$port"
    if nc -z localhost $p 2>/dev/null; then
        echo -e "${GREEN}✓${NC} $name gRPC 端口 $p 可访问"
    else
        echo -e "${RED}✗${NC} $name gRPC 端口 $p 不可访问"
    fi
done
echo ""

# 检查基础设施连接
echo "5. 检查基础设施连接"
echo "----------------------------------------"
echo "PostgreSQL (10.0.0.10:5432):"
if nc -z 10.0.0.10 5432 2>/dev/null; then
    echo -e "  ${GREEN}✓${NC} 可连接"
else
    echo -e "  ${RED}✗${NC} 不可连接"
fi

echo "Redis (10.0.0.10:6379):"
if nc -z 10.0.0.10 6379 2>/dev/null; then
    echo -e "  ${GREEN}✓${NC} 可连接"
else
    echo -e "  ${RED}✗${NC} 不可连接"
fi

echo "Kafka (10.0.0.10:9092):"
if nc -z 10.0.0.10 9092 2>/dev/null; then
    echo -e "  ${GREEN}✓${NC} 可连接"
else
    echo -e "  ${RED}✗${NC} 不可连接"
fi

echo "Etcd (10.0.0.10:2379):"
if nc -z 10.0.0.10 2379 2>/dev/null; then
    echo -e "  ${GREEN}✓${NC} 可连接"
else
    echo -e "  ${RED}✗${NC} 不可连接"
fi

echo "ClickHouse (10.0.0.10:9000):"
if nc -z 10.0.0.10 9000 2>/dev/null; then
    echo -e "  ${GREEN}✓${NC} 可连接"
else
    echo -e "  ${RED}✗${NC} 不可连接"
fi
echo ""

# 总结
echo "=========================================="
echo "检查完成"
echo "=========================================="
