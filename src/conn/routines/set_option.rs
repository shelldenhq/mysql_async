use futures_core::future::BoxFuture;
use futures_util::FutureExt;
use mysql_common::constants::Command;

use crate::Conn;

use super::Routine;

/// Shellden patch: a routine that executes `COM_SET_OPTION` for
/// multi-statements (`MYSQL_OPTION_MULTI_STATEMENTS_ON` = 0, `_OFF` = 1).
#[derive(Debug, Copy, Clone)]
pub struct MultiStatementsRoutine(pub bool);

impl Routine<()> for MultiStatementsRoutine {
    fn call<'a>(self, conn: &'a mut Conn) -> BoxFuture<'a, crate::Result<()>>
    where
        Self: 'a,
    {
        let option: u16 = if self.0 { 0 } else { 1 };
        async move {
            conn.write_command_data(Command::COM_SET_OPTION, option.to_le_bytes())
                .await?;
            conn.read_packet().await?;
            Ok(())
        }
        .boxed()
    }
}
