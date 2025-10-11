import React from "react";
import {Outlet} from "react-router";
import {Navbar} from "./Navbar.tsx";
import {LogoutDialog} from "./LogoutDialog.tsx";
import {ModalProvider} from "./ModalProvider.tsx";

export const App: React.FC = () => {
	return (
		<ModalProvider>
			<header className="container">
				<Navbar />
			</header>
			<main className="container">
				<Outlet />
			</main>

			<LogoutDialog />
		</ModalProvider>
	);
};
