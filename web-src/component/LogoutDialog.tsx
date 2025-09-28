import React from "react";
import {ConfirmDialog} from "./ConfirmDialog.tsx";
import {useLogout} from "./AuthProvider.tsx";

export const LOGOUT_DIALOG_ID = "logout";

export const LogoutDialog: React.FC = () => {
	const logout = useLogout();

	return (
		<ConfirmDialog id={LOGOUT_DIALOG_ID} title="Logout" confirmText="Logout" confirmColor="bad" onConfirm={logout}>
			You're going to logout. Are you sure?
		</ConfirmDialog>
	);
};
