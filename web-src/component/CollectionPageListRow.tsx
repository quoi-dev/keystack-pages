import React, {useCallback} from "react";
import {useNavigate} from "react-router";
import * as api from "../client";

export interface CollectionPageListRowProps {
	item: api.CollectionPage;
	position: number;
	itemCount: number;
	onMove?: (item: api.CollectionPage, toPosition: number) => void;
}

export const CollectionPageListRow: React.FC<CollectionPageListRowProps> = ({item, position, itemCount, onMove}) => {
	const navigate = useNavigate();

	const handleClick = useCallback(() => {
		navigate(`/site/${item.site_uuid}/page/${item.uuid}`);
	}, [item]);

	const handlePositionClick = useCallback((evt: React.MouseEvent) => {
		evt.stopPropagation();
	}, []);

	const handleMoveUpClick = useCallback(
		(evt: React.MouseEvent) => {
			evt.stopPropagation();
			onMove?.(item, position - 1);
		},
		[item, position, onMove]
	);

	const handleMoveDownClick = useCallback(
		(evt: React.MouseEvent) => {
			evt.stopPropagation();
			onMove?.(item, position + 1);
		},
		[item, position, onMove]
	);

	return (
		<tr className="clickable" onClick={handleClick}>
			<td onClick={handlePositionClick} style={{cursor: "auto"}}>
				<div role="group" className="collection-page-position-control">
					<button type="button" onClick={handleMoveUpClick} disabled={position <= 0}>
						-
					</button>
					<input id={`collection-page-${item.uuid}-position`} value={item.position ?? "???"} readOnly />
					<button type="button" onClick={handleMoveDownClick} disabled={position >= itemCount - 1}>
						+
					</button>
				</div>
			</td>
			<td>{item.path}</td>
			<td>{item.lang}</td>
			<td>{item.title}</td>
			<td>{item.published_at !== undefined ? "✔" : ""}</td>
		</tr>
	);
};
