import React, {useCallback} from "react";
import {useNavigate} from "react-router";
import * as api from "../client";
import {DateTimeView} from "./DateTimeView.tsx";

export interface PageListRowProps {
	item: api.Page;
}

export const PageListRow: React.FC<PageListRowProps> = ({item}) => {
	const navigate = useNavigate();
	const pageUuid = item.uuid;
	const siteUuid = item.site_uuid;

	const handleClick = useCallback(() => {
		navigate(`/site/${siteUuid}/page/${pageUuid}`);
	}, [siteUuid, pageUuid]);

	return (
		<tr className="clickable" onClick={handleClick}>
			<td>{item.path}</td>
			<td>{item.lang}</td>
			<td>{item.title}</td>
			<td>{item.published_at !== undefined ? "✔" : ""}</td>
			<td>
				<DateTimeView value={item.created_at} />
			</td>
		</tr>
	);
};
