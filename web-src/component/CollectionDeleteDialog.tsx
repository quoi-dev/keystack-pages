import React, {useCallback} from "react";
import * as api from "../client";
import {ConfirmDialog} from "./ConfirmDialog.tsx";

export const COLLECTION_DELETE_DIALOG_ID = "collection-delete";

export interface CollectionDeleteDialogProps {
	collection: api.CollectionDetails;
	onComplete?: () => void;
}

export const CollectionDeleteDialog: React.FC<CollectionDeleteDialogProps> = ({collection, onComplete}) => {
	const collectionUuid = collection.uuid;

	const handleConfirm = useCallback(async () => {
		const res = await api.deleteCollection({
			path: {uuid: collectionUuid}
		});
		if (res.error) {
			throw new Error(res.error.error ?? `Error ${res.response.status}`);
		}
		onComplete?.();
	}, [collectionUuid, onComplete]);

	return (
		<ConfirmDialog
			id={COLLECTION_DELETE_DIALOG_ID}
			title="Delete collection"
			confirmText="Delete"
			onConfirm={handleConfirm}
		>
			<p>
				You're going to delete collection <strong>{collection.name}</strong>.
			</p>
			<p>This action cannot be undone. Are you sure?</p>
		</ConfirmDialog>
	);
};
