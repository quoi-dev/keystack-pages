import React, {useCallback, useEffect, useState} from "react";
import {useNavigate, useParams} from "react-router";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {CollectionListRow} from "./CollectionListRow.tsx";

export const CollectionList: React.FC = () => {
	const navigate = useNavigate();
	const {siteUuid} = useParams<"siteUuid">();
	const [error, setError] = useState<string | null>(null);
	const [collections, setCollections] = useState<api.Collection[] | null>(null);
	const [refreshCount, setRefreshCount] = useState(0);

	useEffect(() => {
		if (siteUuid === undefined) {
			return;
		}
		(async () => {
			try {
				setError(null);
				setCollections(null);
				const res = await api.getCollectionsBySiteUuid({
					path: {site_uuid: siteUuid}
				});
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					return;
				}
				setCollections(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
			}
		})();
	}, [siteUuid, refreshCount]);

	const handleRefreshClick = useCallback(() => setRefreshCount(x => x + 1), []);

	const handleCreateClick = useCallback(() => {
		if (siteUuid === undefined) {
			return;
		}
		navigate(`/site/${siteUuid}/collection/create`);
	}, [siteUuid]);

	return (
		<>
			<div className="header-with-buttons">
				<h1>Collections</h1>
				<div role="group">
					<button onClick={handleCreateClick} disabled={siteUuid === undefined}>
						Create
					</button>
					<button onClick={handleRefreshClick} className="secondary">
						Refresh
					</button>
				</div>
			</div>
			<ErrorAlert error={error} />
			<div className="overflow-auto">
				<table>
					<thead>
						<tr>
							<th>Name</th>
							<th style={{width: 0, whiteSpace: "nowrap"}}>Created at</th>
						</tr>
					</thead>
					<tbody>
						{collections ? (
							collections.length ? (
								collections.map(item => <CollectionListRow key={item.uuid} item={item} />)
							) : (
								<tr>
									<td colSpan={2}>No collections found</td>
								</tr>
							)
						) : (
							<tr>
								<td colSpan={2}>Loading...</td>
							</tr>
						)}
					</tbody>
				</table>
			</div>
		</>
	);
};
