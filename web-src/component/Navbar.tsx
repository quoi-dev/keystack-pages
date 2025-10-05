import React from "react";
import {Link, useParams} from "react-router";

export const Navbar: React.FC = () => {
	const {siteUuid} = useParams<{siteUuid?: string}>();
	return (
		<nav>
			<ul>
				<li>
					<strong>Keystack Pages</strong>
				</li>
			</ul>
			<ul>
				<li>
					<Link to="/">Dashboard</Link>
				</li>
				<li>
					<Link to="/sites">Sites</Link>
				</li>
				{siteUuid !== undefined && (
					<li>
						<Link to={`/site/${siteUuid}/pages`}>Pages</Link>
					</li>
				)}
				{siteUuid !== undefined && (
					<li>
						<Link to={`/site/${siteUuid}/collections`}>Collections</Link>
					</li>
				)}
				<li>
					<Link to="/my-user-details">My profile</Link>
				</li>
			</ul>
		</nav>
	);
};
