import React, {useCallback} from "react";
import {useNavigate} from "react-router";
import * as api from "../client";
import {DateTimeView} from "./DateTimeView.tsx";

export interface CollectionListRowProps {
	item: api.Collection;
}

export const CollectionListRow: React.FC<CollectionListRowProps> = ({item}) => {
	const navigate = useNavigate();
	const collectionUuid = item.uuid;
	const siteUuid = item.site_uuid;

	const handleClick = useCallback(() => {
		navigate(`/site/${siteUuid}/collection/${collectionUuid}`);
	}, [siteUuid, collectionUuid]);

	return (
		<tr className="clickable" onClick={handleClick}>
			<td>{item.name}</td>
			<td>
				<DateTimeView value={item.created_at} />
			</td>
		</tr>
	);
};
