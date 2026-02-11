#!/bin/bash
# IAM 服务停止脚本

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
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  IAM 服务停止脚本"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

SERVICES=("iam-tenant" "iam-identity" "iam-access")

for service in "${SERVICES[@]}"; do
    pid_file="logs/${service}.pid"
    
    if [ -f "$pid_file" ]; then
        pid=$(cat "$pid_file")
        
        if ps -p $pid > /dev/null 2>&1; then
            print_info "停止 $service (PID: $pid)..."
            kill $pid 2>/dev/null || true
            
            # 等待进程结束
            for i in {1..10}; do
                if ! ps -p $pid > /dev/null 2>&1; then
                    break
                fi
                sleep 1
            done
            
            # 如果还没结束，强制杀死
            if ps -p $pid > /dev/null 2>&1; then
                print_warning "强制停止 $service..."
                kill -9 $pid 2>/dev/null || true
            fi
            
            print_success "$service 已停止"
        else
            print_warning "$service 进程不存在 (PID: $pid)"
        fi
        
        rm -f "$pid_file"
    else
        print_warning "$service PID 文件不存在"
        
        # 尝试通过进程名查找并杀死
        pkill -f "target/release/$service" 2>/dev/null && {
            print_success "通过进程名停止了 $service"
        } || {
            print_info "$service 未运行"
        }
    fi
done

echo ""
print_success "所有 IAM 服务已停止"
