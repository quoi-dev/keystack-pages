import React, {useCallback} from "react";
import {ConfirmDialog} from "./ConfirmDialog.tsx";
import {useLogout} from "./AuthProvider.tsx";
import type {ModalBaseProps} from "./ModalProvider.tsx";

export interface LogoutDialogProps extends ModalBaseProps<boolean> {}

export const LogoutDialog: React.FC<LogoutDialogProps> = ({onResult}) => {
	const logout = useLogout();

	const handleConfirm = useCallback(() => {
		logout();
	}, [logout]);

	return (
		<ConfirmDialog title="Logout" confirmText="Logout" onConfirm={handleConfirm} onResult={onResult}>
			You're going to logout. Are you sure?
		</ConfirmDialog>
	);
};
