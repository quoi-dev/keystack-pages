import React, {useCallback, useState} from "react";
import {useParams} from "react-router";
import * as api from "../client";
import {Dialog} from "./Dialog.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";

export const COLLECTION_SELECT_DIALOG_ID = "collection-select";

export interface CollectionSelectDialogProps {
	onSelect: (collection: api.Collection) => void;
}

export const CollectionSelectDialog: React.FC<CollectionSelectDialogProps> = ({onSelect}) => {
	const ref = useDialogRef(COLLECTION_SELECT_DIALOG_ID);
	const {siteUuid} = useParams<"siteUuid">();
	const [collections, setCollections] = useState<api.Collection[] | null>(null);
	const [loading, setLoading] = useState(false);
	const [error, setError] = useState<string | null>(null);

	const handleOpen = useCallback(() => {
		setError(null);
		if (siteUuid === undefined) {
			setCollections([]);
			setLoading(false);
			setError("Site is not selected");
			return;
		}
		setLoading(true);
		setCollections(null);
		(async () => {
			try {
				const res = await api.getCollectionsBySiteUuid({
					path: {site_uuid: siteUuid}
				});
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					setCollections([]);
					return;
				}
				setCollections(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
				setCollections([]);
			} finally {
				setLoading(false);
			}
		})();
	}, [siteUuid]);

	const handleClose = useCallback(() => {
		setCollections(null);
		setLoading(false);
		setError(null);
	}, []);

	const handleCancelClick = useCallback(() => {
		ref.current?.close();
	}, []);

	const handleRowClick = useCallback(
		(collection: api.Collection) => {
			onSelect(collection);
			ref.current?.close();
		},
		[onSelect]
	);

	const rows = collections ?? [];

	return (
		<Dialog
			id={COLLECTION_SELECT_DIALOG_ID}
			title="Select collection"
			error={error}
			onOpen={handleOpen}
			onClose={handleClose}
		>
			<div className="overflow-auto">
				<table>
					<thead>
						<tr>
							<th>Name</th>
						</tr>
					</thead>
					<tbody>
						{loading ? (
							<tr>
								<td>Loading...</td>
							</tr>
						) : rows.length === 0 ? (
							<tr>
								<td>No collections found</td>
							</tr>
						) : (
							rows.map(collection => (
								<tr
									key={collection.uuid}
									className="clickable"
									onClick={() => handleRowClick(collection)}
								>
									<td>{collection.name}</td>
								</tr>
							))
						)}
					</tbody>
				</table>
			</div>
			<footer>
				<button className="secondary" type="button" onClick={handleCancelClick}>
					Cancel
				</button>
			</footer>
		</Dialog>
	);
};
