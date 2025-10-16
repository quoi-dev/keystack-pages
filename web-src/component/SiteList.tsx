import React, {useCallback, useEffect, useState} from "react";
import {useNavigate} from "react-router";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {SiteListRow} from "./SiteListRow.tsx";

export const SiteList: React.FC = () => {
	const navigate = useNavigate();
	const [error, setError] = useState<string | null>(null);
	const [sites, setSites] = useState<api.Site[] | null>(null);
	const [refreshCount, setRefreshCount] = useState(0);

	useEffect(() => {
		(async () => {
			try {
				setError(null);
				const res = await api.getAllSites();
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					return;
				}
				setSites(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
			}
		})();
	}, [refreshCount]);

	const handleRefreshClick = useCallback(() => setRefreshCount(x => x + 1), []);

	const handleCreateClick = useCallback(() => {
		navigate("/site/create");
	}, []);

	return (
		<>
			<div className="header-with-buttons">
				<h1>Sites</h1>
				<div role="group">
					<button onClick={handleCreateClick}>Create</button>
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
							<th>Domain</th>
							<th style={{width: 0, whiteSpace: "nowrap"}}>Created at</th>
						</tr>
					</thead>
					<tbody>
						{sites ? (
							sites.length ? (
								sites.map(key => <SiteListRow key={key.uuid} item={key} />)
							) : (
								<tr>
									<td colSpan={2}>No sites found</td>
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
