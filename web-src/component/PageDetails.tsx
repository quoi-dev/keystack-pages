import React, {useCallback, useEffect, useState} from "react";
import {useBlocker, useNavigate, useParams} from "react-router";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";
import {PAGE_DELETE_DIALOG_ID, PageDeleteDialog} from "./PageDeleteDialog.tsx";
import {useForm} from "react-hook-form";
import {SiteSelect} from "./SiteSelect.tsx";
import {DateTimeView} from "./DateTimeView.tsx";
import {PageEditor} from "./PageEditor.tsx";

interface PageDetailsFormData {
	siteUuid: string | undefined;
	path: string;
	lang: string;
	title: string;
	text: string;
	published: boolean;
}

export const PageDetails: React.FC = () => {
	const navigate = useNavigate();
	const {siteUuid, uuid} = useParams<{siteUuid?: string; uuid?: string}>();
	const deleteDialogRef = useDialogRef(PAGE_DELETE_DIALOG_ID);
	const {control, register, handleSubmit, reset, watch, formState} = useForm<PageDetailsFormData>();
	const [error, setError] = useState<string | null>(null);
	const [page, setPage] = useState<api.PageDetails | null>(null);
	const [loading, setLoading] = useState(false);

	useEffect(() => {
		setError(null);
		setPage(null);
		if (uuid === undefined) {
			return;
		}
		(async () => {
			try {
				setLoading(true);
				const res = await api.getPageDetails({
					path: {uuid}
				});
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					return;
				}
				setPage(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
			} finally {
				setLoading(false);
			}
		})();
	}, [uuid]);

	useEffect(() => {
		if (uuid === undefined) {
			setPage(null);
		}
	}, [uuid]);

	useEffect(() => {
		const nextSiteUuid =
			page?.site_uuid !== undefined && (siteUuid === undefined || siteUuid === page.site_uuid)
				? page.site_uuid
				: siteUuid;
		reset({
			siteUuid: nextSiteUuid,
			path: page?.path ?? "",
			lang: page?.lang ?? "",
			title: page?.title ?? "",
			text: page?.text ?? "",
			published: page?.published_at !== undefined
		});
	}, [page, siteUuid]);

	const watchedSiteUuid = watch("siteUuid");

	useEffect(() => {
		if (watchedSiteUuid === undefined) return;
		if (watchedSiteUuid === siteUuid) return;
		if (uuid === undefined) {
			navigate(`/site/${watchedSiteUuid}/page/create`, {replace: true});
			return;
		}
		navigate(`/site/${watchedSiteUuid}/page/${uuid}`, {replace: true});
	}, [uuid, watchedSiteUuid, siteUuid]);

	const handleUpdateComplete = useCallback(
		(page: api.PageDetails) => {
			setPage(page);
			if (page.uuid !== uuid || page.site_uuid !== siteUuid) {
				navigate(`/site/${page.site_uuid}/page/${page.uuid}`, {replace: true});
			}
		},
		[uuid, siteUuid]
	);

	const isPublished = page?.published_at !== undefined;

	const handleFormSubmit = useCallback(
		(evt: React.FormEvent) => {
			handleSubmit(async data => {
				if (data.siteUuid === undefined) {
					setError("Site is required");
					return;
				}
				try {
					setError(null);
					setLoading(true);
					const res =
						uuid !== undefined
							? await api.updatePage({
									path: {uuid},
									body: {
										site_uuid: data.siteUuid,
										path: data.path,
										lang: data.lang,
										title: data.title,
										text: data.text
									}
								})
							: await api.createPage({
									path: {site_uuid: data.siteUuid},
									body: {
										site_uuid: data.siteUuid,
										path: data.path,
										lang: data.lang,
										title: data.title,
										text: data.text,
										published: data.published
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

	const handlePublishToggle = useCallback(() => {
		if (uuid === undefined) {
			return;
		}
		(async () => {
			try {
				setError(null);
				setLoading(true);
				const res = isPublished
					? await api.unpublishPage({
							path: {uuid}
						})
					: await api.publishPage({
							path: {uuid}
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
		})();
	}, [uuid, isPublished, handleUpdateComplete]);

	const handleDeleteClick = useCallback(() => {
		deleteDialogRef.current?.showModal();
	}, []);

	const deleteTargetSiteUuid = page?.site_uuid ?? siteUuid;

	const handleDeleteComplete = useCallback(() => {
		if (deleteTargetSiteUuid) {
			navigate(`/site/${deleteTargetSiteUuid}/pages`);
			return;
		}
		navigate("/sites");
	}, [deleteTargetSiteUuid]);

	const blocker = useBlocker(formState.isDirty);

	useEffect(() => {
		if (blocker.state !== "blocked") return;
		if (!formState.isDirty || confirm("You're going to leave this page without saving changes. Are you sure?")) {
			blocker.proceed();
		} else {
			blocker.reset();
		}
	}, [blocker.state]);

	useEffect(() => {
		const handler = (evt: Event) => {
			if (!formState.isDirty) return;
			evt.preventDefault();
		};
		window.addEventListener("beforeunload", handler);
		return () => window.removeEventListener("beforeunload", handler);
	}, [formState.isDirty]);

	return (
		<>
			<h1>Page details</h1>
			<ErrorAlert error={error} />
			<form className="margin-block" onSubmit={handleFormSubmit}>
				<p>
					<label htmlFor="page-site">Site</label>
					<SiteSelect
						control={control}
						name="siteUuid"
						id="page-site"
						className="width:100%"
						disabled={loading}
					/>
				</p>
				<p>
					<label htmlFor="page-path">Path</label>
					<input
						id="page-path"
						type="text"
						className="width:100%"
						disabled={loading}
						required
						{...register("path", {required: true})}
					/>
				</p>
				<p>
					<label htmlFor="page-title">Title</label>
					<input
						id="page-title"
						type="text"
						className="width:100%"
						disabled={loading}
						required
						{...register("title", {required: true})}
					/>
				</p>
				<div className="margin-block">
					<label htmlFor="page-text">Text</label>
					<PageEditor control={control} name="text" id="page-text" disabled={loading} />
				</div>
				<p>
					<label htmlFor="page-lang">Language</label>
					<input id="page-lang" type="text" className="width:100%" {...register("lang")} />
				</p>
				{uuid === undefined && (
					<p>
						<label htmlFor="page-published">Published</label>
						<input
							id="page-published"
							type="checkbox"
							role="switch"
							disabled={loading}
							{...register("published")}
						/>
					</p>
				)}
				{uuid !== undefined && (
					<>
						<p>
							<label htmlFor="page-uuid">UUID</label>
							<input
								id="page-uuid"
								type="text"
								className="width:100%"
								value={page?.uuid ?? ""}
								readOnly
							/>
						</p>
						<p>
							<label htmlFor="page-created-at">Created at</label>
							<DateTimeView
								value={page?.created_at}
								render={text => (
									<input
										id="page-created-at"
										type="text"
										className="width:100%"
										value={text}
										readOnly
									/>
								)}
							/>
						</p>
						<p>
							<label htmlFor="page-updated-at">Updated at</label>
							<DateTimeView
								value={page?.updated_at}
								render={text => (
									<input
										id="page-updated-at"
										type="text"
										className="width:100%"
										value={text}
										readOnly
									/>
								)}
							/>
						</p>
						<p>
							<label htmlFor="page-published-at">Published at</label>
							<DateTimeView
								value={page?.published_at}
								render={text => (
									<input
										id="page-published-at"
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
				<section role="toolbar">
					<button className="<big>" disabled={loading}>
						{uuid !== undefined ? "Save" : "Create"}
					</button>
					{uuid !== undefined && (
						<button
							type="button"
							className="<big>"
							disabled={loading || formState.isDirty}
							onClick={handlePublishToggle}
						>
							{isPublished ? "Unpublish" : "Publish"}
						</button>
					)}
					{uuid !== undefined && (
						<button type="button" className="<big> bad" disabled={loading} onClick={handleDeleteClick}>
							Delete
						</button>
					)}
				</section>
			</form>
			{page !== null && <PageDeleteDialog page={page} onComplete={handleDeleteComplete} />}
		</>
	);
};
