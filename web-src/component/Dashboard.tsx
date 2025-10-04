import React, {useCallback, useEffect, useState} from "react";
import {useNavigate} from "react-router";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";

export const Dashboard: React.FC = () => {
	const navigate = useNavigate();
	const [sites, setSites] = useState<api.Site[] | null>(null);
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

	return (
		<>
			<ErrorAlert error={error} />
			{sites === null ? (
				<p>Loading...</p>
			) : sites.length ? (
				sites.map(site => (
					<article key={site.uuid}>
						<header>
							<div className="site-domain">
								{site.favicon_url && (
									<img alt="Favicon" src={site.favicon_url} width={32} height={32} />
								)}
								<div>{site.domain}</div>
							</div>
						</header>
						<div style={{display: "flex", justifyContent: "end"}}>
							<button data-uuid={site.uuid} onClick={handleSitePagesClick}>
								Pages
							</button>
						</div>
					</article>
				))
			) : (
				<article>
					<div style={{display: "flex", justifyContent: "center"}}>
						<button onClick={handleCreateClick}>Create site</button>
					</div>
				</article>
			)}
		</>
	);
};
