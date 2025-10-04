use uuid::Uuid;
use crate::service::AppState;

#[tokio::test]
async fn test_extract_file_uuid() {
	let state = AppState::new_test().await;

	let uuid = Uuid::now_v7();
	let url = format!(
		"/uploads/{}",
		state.files.encode_upload_filename(uuid, ".jpg")
	);
	let extracted_uuid = state.files.extract_file_uuid(&url);
	assert_eq!(extracted_uuid, Some(uuid));

	let prefixed_url = format!("https://example.com/{}", url.trim_start_matches('/'));
	let extracted_uuid = state.files.extract_file_uuid(&prefixed_url);
	assert_eq!(extracted_uuid, None);

	let another_url = "/img.jpg";
	let extracted_uuid = state.files.extract_file_uuid(another_url);
	assert_eq!(extracted_uuid, None);
}

#[tokio::test]
async fn test_extract_file_uuids() {
	let state = AppState::new_test().await;

	let uuid1 = Uuid::now_v7();
	let url1 = format!(
		"/uploads/{}",
		state.files.encode_upload_filename(uuid1, ".jpg")
	);
	let uuid2 = Uuid::now_v7();
	let url2 = format!(
		"/uploads/{}",
		state.files.encode_upload_filename(uuid2, ".jpg")
	);

	let text = format!("<img src=\"{url1}\">\n{url2}");
	let extracted = state.files.extract_file_uuids(&text);
	assert_eq!(extracted.len(), 2);
	assert_eq!(extracted.contains(&uuid1), true);
	assert_eq!(extracted.contains(&uuid2), true);
}
