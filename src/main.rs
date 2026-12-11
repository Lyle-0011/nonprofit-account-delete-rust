use nonprofit_account_delete::{account_deletion::{delete_account, CampaignReport}, InfraiClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user_id = std::env::var("DELETED_USER_ID")?;
    let account_key_id = std::env::var("DELETED_ACCOUNT_KEY_ID")?;
    let client = InfraiClient::from_env()?;
    let result = delete_account(&client, &user_id, &account_key_id, CampaignReport {
        campaign_id: "spring-drive".into(), receipt_count: 12, reminder_count: 3,
    }, true).await?;
    println!("account deletion decision: {result:?}");
    Ok(())
}

