import React from "react";
import {Link, useParams} from "react-router";

export const Navbar: React.FC = () => {
	const {siteUuid} = useParams<{siteUuid?: string}>();
	return (
		<header className="navbar">
			<nav aria-label="Sections">
				<ul role="list">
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
				</ul>
			</nav>
			<nav aria-label="Account">
				<ul role="list">
					<li>
						<Link to="/my-user-details">My profile</Link>
					</li>
				</ul>
			</nav>
		</header>
	);
};
