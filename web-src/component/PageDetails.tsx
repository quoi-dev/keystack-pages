import React, {useCallback, useEffect, useMemo, useRef, useState} from "react";
import {useBlocker, useNavigate, useParams} from "react-router";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";
import {PAGE_DELETE_DIALOG_ID, PageDeleteDialog} from "./PageDeleteDialog.tsx";
import {useForm} from "react-hook-form";
import {DateTimeView} from "./DateTimeView.tsx";
import {PageEditor} from "./PageEditor.tsx";
import {SiteSelect} from "./SiteSelect.tsx";
import {CollectionMultiSelect} from "./CollectionMultiSelect.tsx";

interface PageDetailsFormData {
	siteUuid: string | undefined;
	path: string;
	lang: string;
	title: string;
	type: api.PageType;
	text: string;
	published: boolean;
	collections: api.CollectionRef[];
}

export const PageDetails: React.FC = () => {
	const navigate = useNavigate();
	const [sites, setSites] = useState<api.Site[] | null>(null);
	const {siteUuid, uuid} = useParams<{siteUuid?: string; uuid?: string}>();
	const deleteDialogRef = useDialogRef(PAGE_DELETE_DIALOG_ID);
	const {control, register, handleSubmit, reset, watch, formState, getValues} = useForm<PageDetailsFormData>();
	const [error, setError] = useState<string | null>(null);
	const [page, setPage] = useState<api.PageDetails | null>(null);
	const [loading, setLoading] = useState(false);
	const editorSyncFnRef = useRef<() => boolean>(null);
	const editorResetFnRef = useRef<(value: string) => void>(null);
	const pageSiteUuid = watch("siteUuid");
	const pageType = watch("type");

	useEffect(() => {
		setError(null);
		setPage(null);
		(async () => {
			try {
				setLoading(true);
				if (sites === null) {
					const sitesRes = await api.getAllSites();
					if (sitesRes.error) {
						setError(sitesRes.error.error ?? `Error ${sitesRes.response.status}`);
						return;
					}
					setSites(sitesRes.data);
				}
				if (uuid === undefined) {
					return;
				}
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
			type: page?.type ?? "HTML",
			text: page?.text ?? "",
			collections: page?.collections ?? [],
			published: page?.published_at !== undefined
		});
		if ((page?.type ?? "HTML") === "HTML") {
			editorResetFnRef.current?.(page?.text ?? "");
		} else {
			editorSyncFnRef.current = null;
			editorResetFnRef.current = null;
		}
	}, [page, siteUuid]);

	useEffect(() => {
		if (pageSiteUuid === undefined) return;
		if (pageSiteUuid === siteUuid) return;
		if (uuid === undefined) {
			navigate(`/site/${pageSiteUuid}/page/create`, {replace: true});
			return;
		}
		navigate(`/site/${pageSiteUuid}/page/${uuid}`, {replace: true});
	}, [uuid, pageSiteUuid, siteUuid]);

	const handleUpdateComplete = useCallback(
		(page: api.PageDetails) => {
			setPage(page);
			if (page.uuid !== uuid || page.site_uuid !== siteUuid) {
				navigate(`/site/${page.site_uuid}/page/${page.uuid}`, {replace: true});
			}
		},
		[uuid, siteUuid]
	);

	const handleFormSubmit = useCallback(
		(evt: React.FormEvent) => {
			editorSyncFnRef.current?.();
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
										type: data.type,
										text: data.text,
										collections: data.collections.map(collection => collection.uuid)
									}
								})
							: await api.createPage({
									path: {site_uuid: data.siteUuid},
									body: {
										site_uuid: data.siteUuid,
										path: data.path,
										lang: data.lang,
										title: data.title,
										type: data.type,
										text: data.text,
										collections: data.collections.map(collection => collection.uuid),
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
		if (formState.isDirty || editorSyncFnRef.current?.()) {
			return;
		}
		(async () => {
			try {
				setError(null);
				setLoading(true);
				const res =
					page?.published_at !== undefined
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
	}, [uuid, page, handleUpdateComplete]);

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
		const isDirty = formState.isDirty || editorSyncFnRef.current?.();
		if (!isDirty || confirm("You're going to leave this page without saving changes. Are you sure?")) {
			blocker.proceed();
		} else {
			blocker.reset();
		}
	}, [blocker.state]);

	useEffect(() => {
		const handler = (evt: Event) => {
			const isDirty = formState.isDirty || editorSyncFnRef.current?.();
			if (!isDirty) return;
			evt.preventDefault();
		};
		window.addEventListener("beforeunload", handler);
		return () => window.removeEventListener("beforeunload", handler);
	}, [formState.isDirty]);

	const publicUrl = useMemo(() => {
		if (page?.published_at === undefined) return null;
		const site = sites?.find(site => site.uuid === page?.site_uuid);
		if (site === undefined) return null;
		const origin =
			/^localhost(:[0-9]+)?$/.test(site.domain) ||
			/^[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}(:[0-9]+)?$/.test(site.domain)
				? `http://${site.domain}`
				: `https://${site.domain}`;
		return page.lang === undefined ? `${origin}${page.path}` : `${origin}/${page.lang}${page.path}`;
	}, [sites, page]);

	useEffect(() => {
		if (pageType === "HTML") {
			editorResetFnRef.current?.(getValues("text"));
		} else {
			editorSyncFnRef.current = null;
			editorResetFnRef.current = null;
		}
		return () => {
			if (pageType === "HTML") {
				editorSyncFnRef.current?.();
			}
		};
	}, [pageType]);

	const pageTypeRegister = register("type");

	const handlePageTypeChange = useCallback((evt: React.ChangeEvent<HTMLSelectElement>) => {
		const newType = evt.target.value as api.PageType;
		if (newType !== "HTML") {
			editorSyncFnRef.current?.();
			editorSyncFnRef.current = null;
			editorResetFnRef.current = null;
		}
		void pageTypeRegister.onChange(evt);
	}, []);

	useEffect(() => {
		if (pageType === "HTML") {
			editorResetFnRef.current?.(getValues("text"));
		}
	}, [pageType]);

	return (
		<>
			<hgroup>
				<h1>Page details</h1>
				{publicUrl && (
					<p>
						<a href={encodeURI(publicUrl)}>{publicUrl}</a>
					</p>
				)}
			</hgroup>
			<ErrorAlert error={error} />
			<form onSubmit={handleFormSubmit}>
				<div className="grid">
					<fieldset>
						<label htmlFor="page-site">Site</label>
						<SiteSelect
							control={control}
							name="siteUuid"
							id="page-site"
							disabled={loading}
							required
							sites={sites}
						/>
					</fieldset>
					<fieldset>
						<label htmlFor="page-path">Path</label>
						<input
							id="page-path"
							type="text"
							disabled={loading}
							required
							{...register("path", {required: true})}
						/>
					</fieldset>
				</div>
				<div className="grid">
					<fieldset>
						<label htmlFor="page-title">Title</label>
						<input
							id="page-title"
							type="text"
							disabled={loading}
							required
							{...register("title", {required: true})}
						/>
					</fieldset>
					<fieldset>
						<label htmlFor="page-type">Type</label>
						<select id="page-type" disabled={loading} {...pageTypeRegister} onChange={handlePageTypeChange}>
							<option value="HTML">HTML</option>
							<option value="TEXT">Text</option>
						</select>
					</fieldset>
				</div>
				<fieldset>
					<label htmlFor="page-text">Text</label>
					{pageType === "TEXT" && (
						<textarea id="page-text" rows={8} disabled={loading} {...register("text")} />
					)}
					{pageType === "HTML" && (
						<PageEditor
							control={control}
							name="text"
							id="page-text"
							disabled={loading}
							syncFnRef={editorSyncFnRef}
							resetFnRef={editorResetFnRef}
						/>
					)}
				</fieldset>
				<div className="grid">
					<fieldset>
						<label htmlFor="page-lang">Language</label>
						<input id="page-lang" type="text" {...register("lang")} />
					</fieldset>
					{uuid === undefined && (
						<fieldset>
							<label htmlFor="page-published">Published</label>
							<input
								id="page-published"
								type="checkbox"
								role="switch"
								disabled={loading}
								{...register("published")}
							/>
						</fieldset>
					)}
					{uuid !== undefined && (
						<fieldset>
							<label htmlFor="page-uuid">UUID</label>
							<input id="page-uuid" type="text" value={page?.uuid ?? ""} readOnly />
						</fieldset>
					)}
				</div>
				<fieldset>
					<label htmlFor="page-collections">Collections</label>
					<CollectionMultiSelect
						control={control}
						name="collections"
						id="page-collections"
						disabled={loading}
					/>
				</fieldset>
				{uuid !== undefined && (
					<div className="grid">
						<fieldset>
							<label htmlFor="page-created-at">Created at</label>
							<DateTimeView
								value={page?.created_at}
								render={text => <input id="page-created-at" type="text" value={text} readOnly />}
							/>
						</fieldset>
						<fieldset>
							<label htmlFor="page-updated-at">Updated at</label>
							<DateTimeView
								value={page?.updated_at}
								render={text => <input id="page-updated-at" type="text" value={text} readOnly />}
							/>
						</fieldset>
						<fieldset>
							<label htmlFor="page-published-at">Published at</label>
							<DateTimeView
								value={page?.published_at}
								render={text => <input id="page-published-at" type="text" value={text} readOnly />}
							/>
						</fieldset>
					</div>
				)}
				<div className="grid">
					<button type="submit" disabled={loading} aria-busy={loading}>
						{uuid !== undefined ? "Save" : "Create"}
					</button>
					{uuid !== undefined && (
						<button
							type="button"
							className="secondary"
							disabled={loading || formState.isDirty}
							onClick={handlePublishToggle}
						>
							{page?.published_at !== undefined ? "Unpublish" : "Publish"}
						</button>
					)}
					{uuid !== undefined && (
						<button type="button" className="contrast" disabled={loading} onClick={handleDeleteClick}>
							Delete
						</button>
					)}
				</div>
			</form>
			{page !== null && <PageDeleteDialog page={page} onComplete={handleDeleteComplete} />}
		</>
	);
};
