import React, {useCallback} from "react";
import * as api from "../client";
import {ConfirmDialog} from "./ConfirmDialog.tsx";

export const SITE_DELETE_DIALOG_ID = "site-delete";

export interface SiteDeleteDialogProps {
	site: api.SiteDetails;
	onComplete?: () => void;
}

export const SiteDeleteDialog: React.FC<SiteDeleteDialogProps> = ({site, onComplete}) => {
	const handleConfirm = useCallback(async () => {
		const res = await api.deleteSite({
			path: {uuid: site.uuid}
		});
		if (res.error) {
			throw new Error(res.error.error ?? `Error ${res.response.status}`);
		}
		onComplete?.();
	}, [site, onComplete]);

	return (
		<ConfirmDialog
			id={SITE_DELETE_DIALOG_ID}
			title="Delete site"
			confirmText="Delete"
			confirmColor="bad"
			onConfirm={handleConfirm}
		>
			<p>
				You're going to delete site <strong>{site.domain}</strong>.
			</p>
			<p>This action cannot be undone. Are you sure?</p>
		</ConfirmDialog>
	);
};
