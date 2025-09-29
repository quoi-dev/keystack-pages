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

	const handleClick = useCallback(() => {
		navigate(`/page/${pageUuid}`);
	}, [pageUuid]);

	return (
		<tr className="clickable" onClick={handleClick}>
			<td>{item.path}</td>
			<td>{item.title}</td>
			<td>{item.published_at !== undefined ? "✔" : ""}</td>
			<td>
				<DateTimeView value={item.updated_at} />
			</td>
		</tr>
	);
};
