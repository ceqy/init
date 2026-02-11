#!/bin/bash
# 批量生成所有服务配置文件

set -e

echo "🔧 生成所有服务配置文件..."
echo ""

# 服务列表（服务名:端口）
SERVICES=(
    # IAM 模块
    "iam-identity:50051"
    "iam-access:50052"
    "iam-tenant:50053"
    
    # MDM 模块
    "mdm-material:50151"
    "mdm-bp:50152"
    
    # 财务模块
    "fi-gl:50201"
    "fi-ap:50202"
    "fi-ar:50203"
    "fi-co:50204"
    "fi-coa:50205"
    "fi-tr:50206"
    
    # 采购模块
    "pm-po:50301"
    "pm-iv:50302"
    "pm-sa:50303"
    "pm-se:50304"
    "pm-vs:50305"
    "pm-ct:50306"
    
    # 制造模块
    "mf-om:50401"
    "mf-pp:50402"
    "mf-qi:50403"
    "mf-sf:50404"
    "mf-kb:50405"
    "mf-eng:50406"
    
    # 供应链模块
    "sc-im:50501"
    "sc-wm:50502"
    "sc-tp:50503"
    "sc-df:50504"
    "sc-bt:50505"
    "sc-vs:50506"
    
    # 销售模块
    "sd-so:50601"
    "sd-pe:50602"
    "sd-rr:50603"
    "sd-an:50604"
    
    # 资产管理
    "am-ah:50701"
    "am-eh:50702"
    "am-gs:50703"
    "am-pm:50704"
    
    # 客户服务
    "cs-cb:50801"
    "cs-fd:50802"
    "cs-wc:50803"
    
    # 人力资源
    "hr-ex:50901"
    "hr-ta:50902"
    
    # 研发
    "rd-pl:51001"
    "rd-ps:51002"
    
    # 组织
    "org-enterprise:51101"
)

mkdir -p config/services

for service_config in "${SERVICES[@]}"; do
    IFS=':' read -r service port <<< "$service_config"
    
    # 检查服务目录是否存在
    if [ ! -d "services/$service" ]; then
        echo "⚠️  服务目录不存在: services/$service (跳过)"
        continue
    fi
    
    cat > "config/services/$service.toml" << EOF
# $service 服务配置
# 只包含服务特定的配置，其他配置从 shared.toml 继承

app_name = "$service"

[server]
host = "0.0.0.0"
port = $port
EOF
    
    echo "✅ $service (port: $port)"
done

echo ""
echo "🎉 所有服务配置已生成！"
echo ""
echo "配置文件位置: config/services/"
echo "查看: ls -la config/services/"
