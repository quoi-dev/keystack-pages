import React, {useCallback} from "react";
import * as api from "../client";
import type {ModalBaseProps} from "./ModalProvider.tsx";
import {ConfirmDialog} from "./ConfirmDialog.tsx";

export interface PageDeleteDialogProps extends ModalBaseProps<boolean> {
	page: api.PageDetails;
}

export const PageDeleteDialog: React.FC<PageDeleteDialogProps> = ({page, onResult}) => {
	const pageUuid = page.uuid;

	const handleConfirm = useCallback(async () => {
		const res = await api.deletePage({
			path: {uuid: pageUuid}
		});
		if (res.error) {
			throw new Error(res.error.error ?? `Error ${res.response.status}`);
		}
	}, [pageUuid]);

	return (
		<ConfirmDialog title="Delete page" confirmText="Delete" onConfirm={handleConfirm} onResult={onResult}>
			<p>
				You're going to delete page <strong>{page.title}</strong> ({page.path}).
			</p>
			<p>This action cannot be undone. Are you sure?</p>
		</ConfirmDialog>
	);
};
