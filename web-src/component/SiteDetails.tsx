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
}

export const SiteDetails: React.FC = () => {
	const navigate = useNavigate();
	const {uuid} = useParams<"uuid">();
	const deleteDialogRef = useDialogRef(SITE_DELETE_DIALOG_ID);
	const {register, handleSubmit, reset} = useForm<SiteDetailsFormData>();
	const [error, setError] = useState<string | null>(null);
	const [site, setSite] = useState<api.SiteDetails | null>(null);
	const [loading, setLoading] = useState(false);

	useEffect(() => {
		(async () => {
			setError(null);
			setSite(null);
			if (uuid === undefined) return;
			try {
				setLoading(true);
				const res = await api.getSiteDetails({
					path: {uuid}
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
	}, [uuid]);

	useEffect(() => {
		reset({
			domain: site?.domain ?? ""
		});
	}, [site]);

	const handleUpdateComplete = useCallback(
		(site: api.SiteDetails) => {
			setSite(site);
			if (site.uuid !== uuid) {
				navigate(`/site/${site.uuid}`, {replace: true});
			}
		},
		[uuid]
	);

	const handleFormSubmit = useCallback(
		(evt: React.FormEvent) => {
			handleSubmit(async data => {
				try {
					setError(null);
					setLoading(true);
					const res =
						uuid !== undefined
							? await api.updateSite({
									path: {uuid},
									body: {
										domain: data.domain
									}
								})
							: await api.createSite({
									body: {
										domain: data.domain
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
		[uuid, handleUpdateComplete]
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
				{uuid !== undefined && (
					<>
						<p>
							<label htmlFor="site-uuid">UUID</label>
							<input
								id="site-uuid"
								type="text"
								className="width:100%"
								value={site?.uuid ?? ""}
								readOnly
							/>
						</p>
						<p>
							<label htmlFor="site-created-at">Created at</label>
							<DateTimeView
								value={site?.created_at}
								render={text => (
									<input
										id="site-created-at"
										type="text"
										className="width:100%"
										value={text}
										readOnly
									/>
								)}
							/>
						</p>
					</>
				)}
				<p>
					<label htmlFor="site-domain">Domain</label>
					<input
						id="site-domain"
						type="text"
						className="width:100%"
						disabled={loading}
						required
						{...register("domain", {required: true})}
					/>
				</p>
				<section role="toolbar">
					<button className="<big>" disabled={loading}>
						{uuid !== undefined ? "Save" : "Create"}
					</button>
					{uuid !== undefined && (
						<button type="button" className="<big> bad" disabled={loading} onClick={handleDeleteClick}>
							Delete
						</button>
					)}
				</section>
			</form>
			{site !== null && <SiteDeleteDialog site={site} onComplete={handleDeleteComplete} />}
		</>
	);
};
