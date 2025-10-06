import React, {useCallback} from "react";
import {useNavigate} from "react-router";
import * as api from "../client";

export interface CollectionPageListRowProps {
	item: api.CollectionPage;
}

export const CollectionPageListRow: React.FC<CollectionPageListRowProps> = ({item}) => {
	const navigate = useNavigate();
	const handleClick = useCallback(() => {
		navigate(`/site/${item.site_uuid}/page/${item.uuid}`);
	}, [item]);

	return (
		<tr className="clickable" onClick={handleClick}>
			<td>{item.path}</td>
			<td>{item.lang}</td>
			<td>{item.title}</td>
			<td>{item.published_at !== undefined ? "✔" : ""}</td>
		</tr>
	);
};
