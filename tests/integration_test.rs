//! Integration tests for nextgenrs

use nextgenrs::prelude::*;

#[test]
fn test_intents_creation() {
    let intents = Intents::GUILDS | Intents::GUILD_MESSAGES;
    assert!(intents.contains(Intents::GUILDS));
    assert!(intents.contains(Intents::GUILD_MESSAGES));
    assert!(!intents.contains(Intents::DIRECT_MESSAGES));
}

#[test]
fn test_intents_all() {
    let all = Intents::ALL;
    assert!(all.contains(Intents::GUILDS));
    assert!(all.contains(Intents::MESSAGE_CONTENT));
    assert!(all.contains(Intents::GUILD_MEMBERS));
}

#[test]
fn test_permission_flags() {
    let perms = Permission::BAN_MEMBERS | Permission::KICK_MEMBERS;
    assert!(perms.contains(Permission::BAN_MEMBERS));
    assert!(perms.contains(Permission::KICK_MEMBERS));
    assert!(!perms.contains(Permission::ADMINISTRATOR));
}

#[test]
fn test_app_creation() {
    let app = App::new();
    // App is created successfully with default intents
    assert!(app.rest.base_url().contains("discord.com"));
}

#[test]
fn test_app_with_intents() {
    let intents = Intents::GUILDS | Intents::GUILD_MESSAGES;
    let app = App::new().intents(intents);
    // App accepts custom intents
    assert!(app.rest.base_url().contains("discord.com"));
}

#[test]
fn test_user_tag() {
    let user = User {
        id: "123456789".to_string(),
        username: "TestUser".to_string(),
        discriminator: "0001".to_string(),
        avatar: None,
        bot: false,
        system: false,
        banner: None,
        accent_color: None,
    };

    assert_eq!(user.tag(), "TestUser#0001");
    assert_eq!(user.mention(), "<@123456789>");
}

#[test]
fn test_slash_command_builder() {
    let command = SlashCommandBuilder::new("test")
        .description("Test command")
        .add_string_option("input", "Test input", true)
        .build();

    assert!(command.is_object());
    assert_eq!(command["name"], "test");
    assert_eq!(command["description"], "Test command");
}

#[test]
fn test_embed_builder() {
    let embed = EmbedBuilder::new()
        .title("Test Embed")
        .description("This is a test")
        .color(0xFF0000)
        .footer("Footer text");

    // Embeds are serializable
    let json = serde_json::to_value(embed).unwrap();
    assert_eq!(json["title"], "Test Embed");
}

#[tokio::test]
async fn test_rest_client_creation() {
    let client = RestClient::new();
    client.set_token("test_token").await;
    // Token is set, but we can't verify without making actual requests
}

#[test]
fn test_error_types() {
    let error = Error::rest("Test error");
    assert!(matches!(error, Error::Rest(_)));

    let error = Error::gateway("Gateway error");
    assert!(matches!(error, Error::Gateway(_)));
}
