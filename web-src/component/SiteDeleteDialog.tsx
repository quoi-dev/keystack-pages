import React, {useCallback} from "react";
import * as api from "../client";
import type {ModalBaseProps} from "./ModalProvider.tsx";
import {ConfirmDialog} from "./ConfirmDialog.tsx";

export interface SiteDeleteDialogProps extends ModalBaseProps<boolean> {
	site: api.SiteDetails;
}

export const SiteDeleteDialog: React.FC<SiteDeleteDialogProps> = ({site, onResult}) => {
	const siteUuid = site.uuid;

	const handleConfirm = useCallback(async () => {
		const res = await api.deleteSite({
			path: {uuid: siteUuid}
		});
		if (res.error) {
			throw new Error(res.error.error ?? `Error ${res.response.status}`);
		}
	}, [siteUuid]);

	return (
		<ConfirmDialog title="Delete site" confirmText="Delete" onConfirm={handleConfirm} onResult={onResult}>
			<p>
				You're going to delete site <strong>{site.domain}</strong>.
			</p>
			<p>This action cannot be undone. Are you sure?</p>
		</ConfirmDialog>
	);
};
