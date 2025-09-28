import React, {useCallback} from "react";
import {useAuth} from "./AuthProvider.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";
import {LOGOUT_DIALOG_ID} from "./LogoutDialog.tsx";

export const MyUserDetails: React.FC = () => {
	const user = useAuth();
	const logoutDialogRef = useDialogRef(LOGOUT_DIALOG_ID);

	const handleLogoutClick = useCallback(() => logoutDialogRef.current?.showModal(), []);

	return (
		<>
			<h1>My user details</h1>
			<section>
				<dl className="table rows" style={{width: "auto"}}>
					<div>
						<dt>ID</dt>
						<dd>{user.id}</dd>
					</div>
					<div>
						<dt>E-mail</dt>
						<dd>{user.email}</dd>
					</div>
				</dl>
			</section>
			<section role="toolbar">
				<button className="<big> bad" onClick={handleLogoutClick}>
					Logout
				</button>
			</section>
		</>
	);
};
