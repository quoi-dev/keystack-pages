import React from "react";
import {Link} from "react-router";

export const Navbar: React.FC = () => {
	return (
		<header className="navbar">
			<nav aria-label="Sections">
				<ul role="list">
					<li>
						<Link to="/sites">Sites</Link>
					</li>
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
