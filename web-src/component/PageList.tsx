import React, {useCallback, useEffect, useState} from "react";
import {useNavigate, useParams} from "react-router";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {PageListRow} from "./PageListRow.tsx";

export const PageList: React.FC = () => {
	const navigate = useNavigate();
	const {siteUuid} = useParams<"siteUuid">();
	const [error, setError] = useState<string | null>(null);
	const [pages, setPages] = useState<api.Page[] | null>(null);
	const [refreshCount, setRefreshCount] = useState(0);

	useEffect(() => {
		if (siteUuid === undefined) {
			return;
		}
		(async () => {
			try {
				setError(null);
				setPages(null);
				const res = await api.getPagesBySiteUuid({
					path: {site_uuid: siteUuid}
				});
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					return;
				}
				setPages(res.data);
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
		navigate(`/site/${siteUuid}/page/create`);
	}, [siteUuid]);

	return (
		<>
			<div className="header-with-buttons">
				<h1>Pages</h1>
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
							<th>Path</th>
							<th style={{width: 0}}>Language</th>
							<th>Title</th>
							<th style={{width: 0}}>Published</th>
							<th style={{width: 0, whiteSpace: "nowrap"}}>Created at</th>
						</tr>
					</thead>
					<tbody>
						{pages ? (
							pages.length ? (
								pages.map(key => <PageListRow key={key.uuid} item={key} />)
							) : (
								<tr>
									<td colSpan={5}>No pages found</td>
								</tr>
							)
						) : (
							<tr>
								<td colSpan={5}>Loading...</td>
							</tr>
						)}
					</tbody>
				</table>
			</div>
		</>
	);
};
