fn main() {
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());

    // 编译 auth.proto
    tonic_build::configure()
        .build_server(false)
        .build_client(true)
        .out_dir(&out_dir)
        .compile_protos(&["../proto/iam/auth/v1/auth.proto"], &["../proto"])
        .expect("Failed to compile auth.proto");

    // 编译 user.proto
    tonic_build::configure()
        .build_server(false)
        .build_client(true)
        .out_dir(&out_dir)
        .compile_protos(&["../proto/iam/user/v1/user.proto"], &["../proto"])
        .expect("Failed to compile user.proto");

    // 编译 audit.proto
    tonic_build::configure()
        .build_server(false)
        .build_client(true)
        .out_dir(&out_dir)
        .compile_protos(&["../proto/iam/audit/v1/audit.proto"], &["../proto"])
        .expect("Failed to compile audit.proto");

    // 编译 tenant.proto（添加 serde 支持用于 JSON 序列化）
    // 注意：只为不包含 Timestamp 的类型添加 serde，其他类型手动转换
    tonic_build::configure()
        .build_server(false)
        .build_client(true)
        // 为响应类型添加 serde（不包含 Timestamp 的）
        .type_attribute("cuba.iam.tenant.CreateTenantResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.UpdateTenantResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.DeleteTenantResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.ActivateTenantResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.SuspendTenantResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.UpgradeSubscriptionResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.DowngradeSubscriptionResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.CheckQuotaResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.UpdateQuotaResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.CheckFeatureEnabledResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.ToggleFeatureResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.UpdateConfigResponse", "#[derive(serde::Serialize)]")
        .type_attribute("cuba.iam.tenant.GetTenantStatusResponse", "#[derive(serde::Serialize)]")
        .out_dir(&out_dir)
        .compile_protos(&["../proto/iam/tenant.proto"], &["../proto"])
        .expect("Failed to compile tenant.proto");

    println!("cargo:rerun-if-changed=../proto/iam/auth/v1/auth.proto");
    println!("cargo:rerun-if-changed=../proto/iam/user/v1/user.proto");
    println!("cargo:rerun-if-changed=../proto/iam/audit/v1/audit.proto");
    println!("cargo:rerun-if-changed=../proto/iam/tenant.proto");
}
