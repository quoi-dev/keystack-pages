use assert_matches::assert_matches;
use crate::model::UserDetails;
use crate::service::{AppState, AuthServiceError};

#[tokio::test]
async fn test_mock_tokens() {
	let state = AppState::new_test().await;

	state
		.auth
		.add_mock_token(
			"token",
			UserDetails {
				id: "user1".into(),
				email: "test@example.com".into(),
				profile_url: None,
			},
		)
		.await;
	let user = state.auth.get_user_details("token").await.unwrap();
	assert_eq!(user.id, "user1");
	assert_eq!(user.email, "test@example.com");

	state.auth.delete_mock_token("token").await;
	let res = state.auth.get_user_details("token").await;
	assert_matches!(res, Err(AuthServiceError::InvalidCredentials));
}
