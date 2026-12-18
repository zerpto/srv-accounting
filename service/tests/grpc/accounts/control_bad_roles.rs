use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_accounting::app::App;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::ask::control;

#[tokio::test]
#[serial]
async fn empty_unspecified_unknown_or_duplicate_roles_and_a_bad_tenant_are_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7().to_string();
    let receivable: i32 = ControlAccountRole::AccountsReceivable.into();
    let unspecified: i32 = ControlAccountRole::Unspecified.into();

    let refused: [&[i32]; 4] = [
        &[],
        &[receivable, unspecified],
        &[receivable, 99],
        &[receivable, receivable],
    ];
    for roles in refused {
        let status = control(db, &tenant, roles).await.expect_err("refused");
        assert_eq!(status.code(), Code::InvalidArgument, "roles {roles:?}");
    }

    let status = control(db, "nonsense", &[receivable]).await.unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
    let prefixed = format!("ten-{tenant}");
    let status = control(db, &prefixed, &[receivable]).await.unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);

    assert!(control(db, &tenant, &[receivable]).await.is_ok());
}
