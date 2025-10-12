import "./index.scss";
import locales from "./page-locales.json";
import("./syntaxHighlight.ts");

declare let gtag: Function;

const PRIVACY_POLICY_CONSENT_KEY = "privacy-policy-consent";

const privacyPolicyUrl = (document.querySelector("meta[name=privacy-policy-url]") as HTMLMetaElement | null)?.content;

if ("gtag" in window && privacyPolicyUrl !== undefined) {
	if (localStorage.getItem(PRIVACY_POLICY_CONSENT_KEY) === null) {
		const locale = (locales as any)[document.documentElement.lang ?? "en"] ?? locales.en;
		const block = document.createElement("div");
		block.className = "privacy-banner";
		const text = document.createElement("div");
		text.innerHTML = locale["privacy_msg"].replace("%s", encodeURI(privacyPolicyUrl));
		block.appendChild(text);
		const button = document.createElement("button");
		button.innerText = locale["ok"];
		button.addEventListener("click", () => {
			localStorage.setItem(PRIVACY_POLICY_CONSENT_KEY, "yes");
			gtag("consent", "update", {
				ad_user_data: "granted",
				ad_personalization: "granted",
				ad_storage: "granted",
				analytics_storage: "granted"
			});
			document.body.removeChild(block);
		});
		block.append(button);
		document.body.appendChild(block);
	} else {
		gtag("consent", "update", {
			ad_user_data: "granted",
			ad_personalization: "granted",
			ad_storage: "granted",
			analytics_storage: "granted"
		});
	}
}

const dateTimeElements = document.querySelectorAll(".date-time");
for (let i = 0; i < dateTimeElements.length; i++) {
	const elem = dateTimeElements[i];
	const date = new Date(elem.textContent);
	elem.textContent = date.toLocaleString(undefined, {dateStyle: "medium", timeStyle: "short"});
}
