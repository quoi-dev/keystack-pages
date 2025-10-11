import React, {useCallback} from "react";
import {useAuth} from "./AuthProvider.tsx";
import {LogoutDialog} from "./LogoutDialog.tsx";
import {useShowModal} from "./ModalProvider.tsx";

export const MyUserDetails: React.FC = () => {
	const user = useAuth();
	const showModal = useShowModal();

	const handleEditClick = useCallback(() => {
		if (user.profile_url === undefined) return;
		location.href = user.profile_url;
	}, [user.profile_url]);

	const handleLogoutClick = useCallback(async () => {
		await showModal(LogoutDialog);
	}, [showModal]);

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
