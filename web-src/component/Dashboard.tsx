import React, {useCallback, useEffect, useState} from "react";
import {useNavigate} from "react-router";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";

export const Dashboard: React.FC = () => {
	const navigate = useNavigate();
	const [sites, setSites] = useState<api.SiteDetails[] | null>(null);
	const [error, setError] = useState<string | null>(null);

	useEffect(() => {
		(async () => {
			try {
				setError(null);
				const res = await api.getAllSites();
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					setSites([]);
					return;
				}
				setSites(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
			}
		})();
	}, []);

	const handleSitePagesClick = useCallback((evt: React.MouseEvent<HTMLButtonElement>) => {
		const uuid = evt.currentTarget.dataset.uuid;
		if (uuid) {
			navigate(`/site/${uuid}/pages`);
		}
	}, []);

	const handleCreateClick = useCallback(() => {
		navigate("/site/create");
	}, []);

	if (sites === null) {
		return (
			<>
				<h1>Dashboard</h1>
				<ErrorAlert error={error} />
				<p>Loading...</p>
			</>
		);
	}

	return (
		<>
			<ErrorAlert error={error} />
			{sites.length ? (
				<ul role="list" className="display:flex;flex-direction:column;gap:var(--size-2)">
					{sites.map(site => (
						<li key={site.uuid}>
							<button className="<big> width:100%" data-uuid={site.uuid} onClick={handleSitePagesClick}>
								{site.domain} pages
							</button>
						</li>
					))}
				</ul>
			) : (
				<button className="<big> width:100%" onClick={handleCreateClick}>
					Create site
				</button>
			)}
		</>
	);
};
