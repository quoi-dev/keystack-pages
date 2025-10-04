import React, {useCallback} from "react";
import {useNavigate} from "react-router";
import * as api from "../client";
import {DateTimeView} from "./DateTimeView.tsx";

export interface SiteListRowProps {
	item: api.Site;
}

export const SiteListRow: React.FC<SiteListRowProps> = ({item}) => {
	const navigate = useNavigate();

	const handleClick = useCallback(() => {
		navigate(`/site/${item.uuid}`);
	}, [item]);

	return (
		<tr className="clickable" onClick={handleClick}>
			<td>
				<div className="site-domain">
					{item.favicon_url && <img alt="Favicon" src={item.favicon_url} width={32} height={32} />}
					<div>{item.domain}</div>
				</div>
			</td>
			<td>
				<DateTimeView value={item.created_at} />
			</td>
		</tr>
	);
};
