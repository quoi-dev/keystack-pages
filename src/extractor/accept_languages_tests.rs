use crate::extractor::AcceptLanguages;

#[test]
fn test_parse_languages() {
	let value = "fr-CH, fr;q=0.9, en;q=0.8, de;q=0.7, *;q=0.5";
	let res = AcceptLanguages::parse(value);
	assert_eq!(res, vec!["fr-ch", "fr", "en", "de"]);
}

#[test]
fn test_parse_languages_reorder() {
	let value = "en;q=0.8, fr;q=0.9, de";
	let res = AcceptLanguages::parse(value);
	assert_eq!(res, vec!["de", "fr", "en"]);
}

#[test]
fn test_parse_languages_expand_triplet() {
	let value = "de-DE-1996";
	let res = AcceptLanguages::parse(value);
	assert_eq!(res, vec!["de-de-1996", "de-de", "de"]);
}

#[test]
fn test_parse_languages_skip_zero_quality() {
	let value = "en-US;q=0, fr;q=0.8, es;q=0.0";
	let res = AcceptLanguages::parse(value);
	assert_eq!(res, vec!["fr"]);
}
