import React, {useCallback} from "react";
import {useAuth} from "./AuthProvider.tsx";
import {LOGOUT_DIALOG_ID, LogoutDialog} from "./LogoutDialog.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";

export const App: React.FC = () => {
	const logoutDialogRef = useDialogRef(LOGOUT_DIALOG_ID);
	const userDetails = useAuth();

	const handleLogout = useCallback(() => {
		logoutDialogRef.current?.showModal();
	}, []);

	return (
		<>
			<main>
				<pre>{JSON.stringify(userDetails, null, 2)}</pre>
				<button className="<big>" onClick={handleLogout}>
					Logout
				</button>
			</main>

			<LogoutDialog />
		</>
	);
};
