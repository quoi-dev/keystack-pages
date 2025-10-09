import React, {useCallback} from "react";
import {useParams} from "react-router";
import * as api from "../client";
import {Dialog} from "./Dialog.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";
import {useCollections} from "../hook/useCollections.ts";

export const COLLECTION_SELECT_DIALOG_ID = "collection-select";

export interface CollectionSelectDialogProps {
	onSelect: (collection: api.Collection) => void;
}

export const CollectionSelectDialog: React.FC<CollectionSelectDialogProps> = ({onSelect}) => {
	const ref = useDialogRef(COLLECTION_SELECT_DIALOG_ID);
	const {siteUuid} = useParams<"siteUuid">();
	if (siteUuid === undefined) return null;
	const {data: collections, loading, error} = useCollections(siteUuid);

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
		<Dialog id={COLLECTION_SELECT_DIALOG_ID} title="Select collection" error={error}>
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
