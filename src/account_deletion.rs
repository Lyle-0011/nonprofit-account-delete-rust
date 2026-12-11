use crate::{deletion_decision, DeleteDecision, InfraiClient, InfraiError};

pub struct DonorReceipt { pub id: String }
pub struct VolunteerReminder { pub id: String }
pub struct CampaignReport { pub campaign_id: String, pub receipt_count: usize, pub reminder_count: usize }

pub async fn delete_account(
    client: &InfraiClient,
    user_id: &str,
    account_key_id: &str,
    report: CampaignReport,
    confirmed: bool,
) -> Result<DeleteDecision, InfraiError> {
    if deletion_decision(confirmed, report.receipt_count, report.reminder_count) != DeleteDecision::Ready {
        return Ok(DeleteDecision::RefuseWithoutConfirmation);
    }
    let sessions = client.auth_session_list_for_user(user_id).await?;
    for session_id in sessions { client.auth_session_revoke(&session_id).await?; }
    client.account_keys_revoke(account_key_id).await?;
    Ok(DeleteDecision::Ready)
}

