#!/bin/bash
# 测试配置加载

echo "🧪 Testing configuration loading..."
echo ""

# 清除 Vault 环境变量
unset VAULT_ADDR
unset VAULT_TOKEN
unset VAULT_ROLE_ID
unset VAULT_SECRET_ID
unset USE_VAULT

echo "✅ Vault variables cleared"
echo ""

# 编译
echo "📦 Building..."
cargo build -p mdm-material --quiet 2>&1 | grep -v "Compiling" | grep -v "Finished" || true
echo ""

# 运行服务（5秒后自动停止）
echo "🚀 Starting mdm-material service..."
echo "   (will auto-stop after 5 seconds)"
echo ""

cargo run -p mdm-material 2>&1 &
PID=$!

sleep 5

kill $PID 2>/dev/null || true

echo ""
echo "✅ Test completed!"
echo ""
echo "💡 If you saw 'Loading config from local files' and 'app_name=mdm-material', it works!"
