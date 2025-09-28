import React from "react";
import {Outlet} from "react-router";
import {Navbar} from "./Navbar.tsx";
import {LogoutDialog} from "./LogoutDialog.tsx";

export const App: React.FC = () => {
	return (
		<>
			<Navbar />
			<main>
				<Outlet />
			</main>

			<LogoutDialog />
		</>
	);
};
