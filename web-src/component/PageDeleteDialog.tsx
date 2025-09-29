import React, {useCallback} from "react";
import * as api from "../client";
import {ConfirmDialog} from "./ConfirmDialog.tsx";

export const PAGE_DELETE_DIALOG_ID = "page-delete";

export interface PageDeleteDialogProps {
	page: api.PageDetails;
	onComplete?: () => void;
}

export const PageDeleteDialog: React.FC<PageDeleteDialogProps> = ({page, onComplete}) => {
	const pageUuid = page.uuid;
	const handleConfirm = useCallback(async () => {
		const res = await api.deletePage({
			path: {uuid: pageUuid}
		});
		if (res.error) {
			throw new Error(res.error.error ?? `Error ${res.response.status}`);
		}
		onComplete?.();
	}, [pageUuid, onComplete]);

	return (
		<ConfirmDialog
			id={PAGE_DELETE_DIALOG_ID}
			title="Delete page"
			confirmText="Delete"
			confirmColor="bad"
			onConfirm={handleConfirm}
		>
			<p>
				You're going to delete page <strong>{page.title}</strong> ({page.path}).
			</p>
			<p>This action cannot be undone. Are you sure?</p>
		</ConfirmDialog>
	);
};
