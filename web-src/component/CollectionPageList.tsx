import React, {useEffect, useState} from "react";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {CollectionPageListRow} from "./CollectionPageListRow.tsx";

export interface CollectionPageListProps {
	collectionUuid: string;
	refreshCount?: number;
}

export const CollectionPageList: React.FC<CollectionPageListProps> = ({collectionUuid, refreshCount}) => {
	const [error, setError] = useState<string | null>(null);
	const [pages, setPages] = useState<api.CollectionPage[] | null>(null);

	useEffect(() => {
		(async () => {
			try {
				setError(null);
				setPages(null);
				const res = await api.getCollectionPages({
					path: {uuid: collectionUuid}
				});
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					setPages([]);
					return;
				}
				setPages(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
				setPages([]);
			}
		})();
	}, [collectionUuid, refreshCount]);

	return (
		<>
			<ErrorAlert error={error} />
			<div className="overflow-auto">
				<table>
					<thead>
						<tr>
							<th>Path</th>
							<th>Language</th>
							<th>Title</th>
							<th>Published</th>
						</tr>
					</thead>
					<tbody>
						{pages === null ? (
							<tr>
								<td colSpan={4}>Loading...</td>
							</tr>
						) : pages.length === 0 ? (
							<tr>
								<td colSpan={4}>No pages found</td>
							</tr>
						) : (
							pages.map(page => <CollectionPageListRow key={page.uuid} item={page} />)
						)}
					</tbody>
				</table>
			</div>
		</>
	);
};
