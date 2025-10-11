import React, {useCallback} from "react";
import * as api from "../client";
import type {ModalBaseProps} from "./ModalProvider.tsx";
import {ConfirmDialog} from "./ConfirmDialog.tsx";

export interface CollectionDeleteDialogProps extends ModalBaseProps<boolean> {
	collection: api.CollectionDetails;
}

export const CollectionDeleteDialog: React.FC<CollectionDeleteDialogProps> = ({collection, onResult}) => {
	const collectionUuid = collection.uuid;

	const handleConfirm = useCallback(async () => {
		const res = await api.deleteCollection({
			path: {uuid: collectionUuid}
		});
		if (res.error) {
			throw new Error(res.error.error ?? `Error ${res.response.status}`);
		}
	}, [collectionUuid]);

	return (
		<ConfirmDialog title="Delete collection" confirmText="Delete" onConfirm={handleConfirm} onResult={onResult}>
			<p>
				You're going to delete collection <strong>{collection.name}</strong>.
			</p>
			<p>This action cannot be undone. Are you sure?</p>
		</ConfirmDialog>
	);
};
