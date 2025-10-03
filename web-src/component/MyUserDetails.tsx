import React, {useCallback} from "react";
import {useAuth} from "./AuthProvider.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";
import {LOGOUT_DIALOG_ID} from "./LogoutDialog.tsx";

export const MyUserDetails: React.FC = () => {
	const user = useAuth();
	const logoutDialogRef = useDialogRef(LOGOUT_DIALOG_ID);

	const handleEditClick = useCallback(() => {
		if (user.profile_url === undefined) return;
		location.href = user.profile_url;
	}, [user.profile_url]);

	const handleLogoutClick = useCallback(() => logoutDialogRef.current?.showModal(), []);

	return (
		<>
			<h1>My user details</h1>
			<div className="overflow-auto">
				<table>
					<tbody>
						<tr>
							<td>ID</td>
							<td>
								<strong>{user.id}</strong>
							</td>
						</tr>
						<tr>
							<td>E-mail</td>
							<td>
								<strong>{user.email}</strong>
							</td>
						</tr>
					</tbody>
				</table>
			</div>
			<div className="grid">
				{user.profile_url !== undefined && (
					<button className="secondary" onClick={handleEditClick}>
						Edit
					</button>
				)}
				<button className="contrast" onClick={handleLogoutClick}>
					Logout
				</button>
			</div>
		</>
	);
};
