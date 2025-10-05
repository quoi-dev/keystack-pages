import React, {useCallback, useEffect, useState} from "react";
import {useNavigate, useParams} from "react-router";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";
import {COLLECTION_DELETE_DIALOG_ID, CollectionDeleteDialog} from "./CollectionDeleteDialog.tsx";
import {useForm} from "react-hook-form";
import {DateTimeView} from "./DateTimeView.tsx";
import {SiteSelect} from "./SiteSelect.tsx";
import {CollectionPageList} from "./CollectionPageList.tsx";

interface CollectionDetailsFormData {
	siteUuid: string;
	name: string;
}

export const CollectionDetails: React.FC = () => {
	const navigate = useNavigate();
	const {siteUuid, uuid} = useParams<{siteUuid?: string; uuid?: string}>();
	const deleteDialogRef = useDialogRef(COLLECTION_DELETE_DIALOG_ID);
	const {control, register, handleSubmit, reset, watch} = useForm<CollectionDetailsFormData>();
	const [error, setError] = useState<string | null>(null);
	const [collection, setCollection] = useState<api.CollectionDetails | null>(null);
	const [loading, setLoading] = useState(false);
	const collectionSiteUuid = watch("siteUuid");
	const [refreshCount, setRefreshCount] = useState(0);

	useEffect(() => {
		setError(null);
		setCollection(null);
		(async () => {
			try {
				setLoading(true);
				if (uuid === undefined) {
					return;
				}
				const res = await api.getCollectionDetails({
					path: {uuid}
				});
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					return;
				}
				setCollection(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
			} finally {
				setLoading(false);
			}
		})();
	}, [uuid]);

	useEffect(() => {
		const nextSiteUuid =
			collection?.site_uuid !== undefined && (siteUuid === undefined || siteUuid === collection.site_uuid)
				? collection.site_uuid
				: siteUuid;
		reset({
			siteUuid: nextSiteUuid ?? "",
			name: collection?.name ?? ""
		});
	}, [collection, siteUuid]);

	useEffect(() => {
		if (collectionSiteUuid === undefined || collectionSiteUuid === "") return;
		if (collectionSiteUuid === siteUuid) return;
		if (uuid === undefined) {
			navigate(`/site/${collectionSiteUuid}/collection/create`, {replace: true});
			return;
		}
		navigate(`/site/${collectionSiteUuid}/collection/${uuid}`, {replace: true});
	}, [uuid, collectionSiteUuid, siteUuid]);

	const handleUpdateComplete = useCallback(
		(collection: api.CollectionDetails) => {
			setCollection(collection);
			if (collection.uuid !== uuid || collection.site_uuid !== siteUuid) {
				navigate(`/site/${collection.site_uuid}/collection/${collection.uuid}`, {replace: true});
			}
			setRefreshCount(x => x + 1);
		},
		[uuid, siteUuid]
	);

	const handleFormSubmit = useCallback(
		(evt: React.FormEvent) => {
			handleSubmit(async data => {
				try {
					setError(null);
					setLoading(true);
					const res =
						uuid !== undefined
							? await api.updateCollection({
									path: {uuid},
									body: {
										site_uuid: data.siteUuid,
										name: data.name
									}
								})
							: await api.createCollection({
									path: {site_uuid: data.siteUuid},
									body: {
										site_uuid: data.siteUuid,
										name: data.name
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
		if (collection?.site_uuid !== undefined) {
			navigate(`/site/${collection?.site_uuid}/collections`);
			return;
		}
		navigate("/sites");
	}, [collection?.site_uuid]);

	return (
		<>
			<h1>Collection details</h1>
			<ErrorAlert error={error} />
			<form onSubmit={handleFormSubmit}>
				{uuid !== undefined && (
					<div className="grid">
						<fieldset>
							<label htmlFor="collection-uuid">UUID</label>
							<input id="collection-uuid" type="text" value={collection?.uuid ?? ""} readOnly />
						</fieldset>
						<fieldset>
							<label htmlFor="collection-created-at">Created at</label>
							<DateTimeView
								value={collection?.created_at}
								render={text => <input id="collection-created-at" type="text" value={text} readOnly />}
							/>
						</fieldset>
					</div>
				)}
				<fieldset>
					<label htmlFor="collection-site">Site</label>
					<SiteSelect control={control} name="siteUuid" id="collection-site" disabled={loading} required />
				</fieldset>
				<fieldset>
					<label htmlFor="collection-name">Name</label>
					<input
						id="collection-name"
						type="text"
						disabled={loading}
						required
						{...register("name", {required: true})}
					/>
				</fieldset>
				{uuid !== undefined && (
					<>
						<h2>Pages</h2>
						<CollectionPageList collectionUuid={uuid} refreshCount={refreshCount} />
					</>
				)}
				<div className="grid">
					<button type="submit" disabled={loading} aria-busy={loading}>
						{uuid !== undefined ? "Save" : "Create"}
					</button>
					{uuid !== undefined && (
						<button type="button" className="contrast" disabled={loading} onClick={handleDeleteClick}>
							Delete
						</button>
					)}
				</div>
			</form>
			{collection !== null && (
				<CollectionDeleteDialog collection={collection} onComplete={handleDeleteComplete} />
			)}
		</>
	);
};
