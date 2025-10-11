import React, {useCallback, useRef} from "react";
import {useParams} from "react-router";
import * as api from "../client";
import {useCollections} from "../hook/useCollections.ts";
import type {ModalBaseProps} from "./ModalProvider.tsx";
import {Dialog} from "./Dialog.tsx";

export interface CollectionSelectDialogProps extends ModalBaseProps<api.Collection | undefined> {}

export const CollectionSelectDialog: React.FC<CollectionSelectDialogProps> = ({onResult}) => {
	const ref = useRef<HTMLDialogElement>(null);
	const {siteUuid} = useParams<"siteUuid">();
	const {
		data: collections,
		loading,
		error
	} = siteUuid !== undefined ? useCollections(siteUuid) : {data: [], loading: false, error: undefined};

	const handleCancelClick = useCallback(() => {
		ref.current?.close();
	}, []);

	const handleRowClick = useCallback(
		(collection: api.Collection) => {
			onResult?.(collection);
			ref.current?.close();
		},
		[onResult]
	);

	const rows = collections ?? [];

	return (
		<Dialog ref={ref} title="Select collection" error={error} onResult={onResult}>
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
