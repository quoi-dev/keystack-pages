import React, {useCallback, useEffect, useState} from "react";
import {useNavigate, useParams} from "react-router";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {useForm} from "react-hook-form";
import {SITE_DELETE_DIALOG_ID, SiteDeleteDialog} from "./SiteDeleteDialog.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";
import {DateTimeView} from "./DateTimeView.tsx";

interface SiteDetailsFormData {
	domain: string;
	fallbackLang: string;
	googleTagId: string;
	privacyPolicyUrl: string;
}

export const SiteDetails: React.FC = () => {
	const navigate = useNavigate();
	const {siteUuid} = useParams<"siteUuid">();
	const deleteDialogRef = useDialogRef(SITE_DELETE_DIALOG_ID);
	const {register, handleSubmit, reset} = useForm<SiteDetailsFormData>();
	const [error, setError] = useState<string | null>(null);
	const [site, setSite] = useState<api.SiteDetails | null>(null);
	const [loading, setLoading] = useState(false);

	useEffect(() => {
		(async () => {
			setError(null);
			setSite(null);
			if (siteUuid === undefined) return;
			try {
				setLoading(true);
				const res = await api.getSiteDetails({
					path: {uuid: siteUuid}
				});
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					return;
				}
				setSite(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
			} finally {
				setLoading(false);
			}
		})();
	}, [siteUuid]);

	useEffect(() => {
		reset({
			domain: site?.domain ?? "",
			fallbackLang: site?.fallback_lang ?? "",
			googleTagId: site?.google_tag_id ?? "",
			privacyPolicyUrl: site?.privacy_policy_url ?? ""
		});
	}, [site]);

	const handleUpdateComplete = useCallback(
		(site: api.SiteDetails) => {
			setSite(site);
			if (site.uuid !== siteUuid) {
				navigate(`/site/${site.uuid}`, {replace: true});
			}
		},
		[siteUuid]
	);

	const handleFormSubmit = useCallback(
		(evt: React.FormEvent) => {
			handleSubmit(async data => {
				try {
					setError(null);
					setLoading(true);
					const res =
						siteUuid !== undefined
							? await api.updateSite({
									path: {uuid: siteUuid},
									body: {
										domain: data.domain,
										fallback_lang: data.fallbackLang,
										google_tag_id: data.googleTagId,
										privacy_policy_url: data.privacyPolicyUrl
									}
								})
							: await api.createSite({
									body: {
										domain: data.domain,
										fallback_lang: data.fallbackLang,
										google_tag_id: data.googleTagId,
										privacy_policy_url: data.privacyPolicyUrl
									}
								});
					if (res.error) {
						setError(res.error.error ?? `Error ${res.response.status}`);
						return;
					}
					handleUpdateComplete(res.data);
				} catch (err: any) {
					setError(err.message ?? err.toString());
				} finally {
					setLoading(false);
				}
			})(evt);
		},
		[siteUuid, handleUpdateComplete]
	);

	const handleDeleteClick = useCallback(() => {
		deleteDialogRef.current?.showModal();
	}, []);

	const handleDeleteComplete = useCallback(() => {
		navigate("/sites");
	}, []);

	return (
		<>
			<h1>Site details</h1>
			<ErrorAlert error={error} />
			<form onSubmit={handleFormSubmit}>
				{siteUuid !== undefined && (
					<div className="grid">
						<fieldset>
							<label htmlFor="site-uuid">UUID</label>
							<input id="site-uuid" type="text" value={site?.uuid ?? ""} readOnly />
						</fieldset>
						<fieldset>
							<label htmlFor="site-created-at">Created at</label>
							<DateTimeView
								value={site?.created_at}
								render={text => <input id="site-created-at" type="text" value={text} readOnly />}
							/>
						</fieldset>
					</div>
				)}
				<fieldset>
					<label htmlFor="site-domain">Domain</label>
					<input
						id="site-domain"
						type="text"
						disabled={loading}
						required
						{...register("domain", {required: true})}
					/>
				</fieldset>
				<div className="grid">
					<fieldset>
						<label htmlFor="site-fallback-lang">Fallback language</label>
						<input id="site-fallback-lang" type="text" disabled={loading} {...register("fallbackLang")} />
					</fieldset>
					<fieldset>
						<label htmlFor="site-google-tag-id">Google Tag ID</label>
						<input id="site-google-tag-id" type="text" disabled={loading} {...register("googleTagId")} />
					</fieldset>
				</div>
				<div className="grid">
					<fieldset>
						<label htmlFor="site-privacy-policy-url">Privacy policy URL</label>
						<input
							id="site-privacy-policy-url"
							type="text"
							disabled={loading}
							{...register("privacyPolicyUrl")}
						/>
						<small>Recommended if you've specified Google Tag ID. Can be a relative path.</small>
					</fieldset>
				</div>
				<div className="grid">
					<button type="submit" disabled={loading} aria-busy={loading}>
						{siteUuid !== undefined ? "Save" : "Create"}
					</button>
					{siteUuid !== undefined && (
						<button type="button" className="contrast" disabled={loading} onClick={handleDeleteClick}>
							Delete
						</button>
					)}
				</div>
			</form>
			{site !== null && <SiteDeleteDialog site={site} onComplete={handleDeleteComplete} />}
		</>
	);
};
