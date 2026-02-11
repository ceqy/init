#!/bin/bash
# IAM 服务验证脚本
# 检查所有 IAM 服务的运行状态

set -e

echo "🔍 验证 IAM 服务状态"
echo "===================="
echo ""

# 颜色定义
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 检查函数
check_health() {
    local service=$1
    local port=$2
    
    echo -n "检查 $service (端口 $port)... "
    
    if response=$(curl -s -w "%{http_code}" http://localhost:$port/health -o /tmp/health_response 2>&1); then
        http_code=$(echo "$response" | tail -n1)
        if [ "$http_code" = "200" ]; then
            status=$(cat /tmp/health_response | grep -o '"status":"[^"]*"' | cut -d'"' -f4)
            if [ "$status" = "healthy" ]; then
                echo -e "${GREEN}✅ 健康${NC}"
                return 0
            else
                echo -e "${YELLOW}⚠️  状态: $status${NC}"
                return 1
            fi
        else
            echo -e "${RED}❌ HTTP $http_code${NC}"
            return 1
        fi
    else
        echo -e "${RED}❌ 无法连接${NC}"
        return 1
    fi
}

# 检查进程
check_process() {
    local service=$1
    echo -n "检查 $service 进程... "
    
    if pgrep -f "$service" > /dev/null; then
        echo -e "${GREEN}✅ 运行中${NC}"
        return 0
    else
        echo -e "${RED}❌ 未运行${NC}"
        return 1
    fi
}

# 检查 Etcd 注册
check_etcd_registration() {
    local service=$1
    echo -n "检查 $service Etcd 注册... "
    
    if command -v etcdctl &> /dev/null; then
        if etcdctl --endpoints=http://10.0.0.10:2379 get /services/$service --prefix 2>/dev/null | grep -q "$service"; then
            echo -e "${GREEN}✅ 已注册${NC}"
            return 0
        else
            echo -e "${YELLOW}⚠️  未找到注册信息${NC}"
            return 1
        fi
    else
        echo -e "${YELLOW}⚠️  etcdctl 未安装，跳过${NC}"
        return 0
    fi
}

echo "1. 健康检查"
echo "----------"
check_health "iam-tenant" 51053
TENANT_HEALTH=$?

check_health "iam-identity" 51051
IDENTITY_HEALTH=$?

check_health "iam-access" 51052
ACCESS_HEALTH=$?

echo ""
echo "2. 进程检查"
echo "----------"
check_process "iam-tenant"
TENANT_PROCESS=$?

check_process "iam-identity"
IDENTITY_PROCESS=$?

check_process "iam-access"
ACCESS_PROCESS=$?

echo ""
echo "3. Etcd 注册检查"
echo "---------------"
check_etcd_registration "iam-tenant"
check_etcd_registration "iam-identity"
check_etcd_registration "iam-access"

echo ""
echo "===================="
echo "📊 验证结果汇总"
echo "===================="

TOTAL_CHECKS=6
PASSED_CHECKS=0

[ $TENANT_HEALTH -eq 0 ] && ((PASSED_CHECKS++))
[ $IDENTITY_HEALTH -eq 0 ] && ((PASSED_CHECKS++))
[ $ACCESS_HEALTH -eq 0 ] && ((PASSED_CHECKS++))
[ $TENANT_PROCESS -eq 0 ] && ((PASSED_CHECKS++))
[ $IDENTITY_PROCESS -eq 0 ] && ((PASSED_CHECKS++))
[ $ACCESS_PROCESS -eq 0 ] && ((PASSED_CHECKS++))

echo ""
echo "通过检查: $PASSED_CHECKS/$TOTAL_CHECKS"

if [ $PASSED_CHECKS -eq $TOTAL_CHECKS ]; then
    echo -e "${GREEN}✅ 所有 IAM 服务运行正常！${NC}"
    exit 0
elif [ $PASSED_CHECKS -ge 3 ]; then
    echo -e "${YELLOW}⚠️  部分服务存在问题${NC}"
    exit 1
else
    echo -e "${RED}❌ 多个服务存在严重问题${NC}"
    exit 2
fi
