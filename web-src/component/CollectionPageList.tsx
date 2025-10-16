import React, {useCallback, useEffect, useMemo, useState} from "react";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {CollectionPageListRow} from "./CollectionPageListRow.tsx";

export interface CollectionPageListProps {
	collectionUuid: string;
	refreshCount?: number;
}

export const CollectionPageList: React.FC<CollectionPageListProps> = ({collectionUuid, refreshCount}) => {
	const [error, setError] = useState<string | null>(null);
	const [pages, setPages] = useState<api.CollectionPage[] | null>(null);
	const [pageOrderDirty, setPageOrderDirty] = useState(false);
	const [loading, setLoading] = useState(false);

	useEffect(() => {
		(async () => {
			try {
				setError(null);
				setPages(null);
				setLoading(true);
				const res = await api.getCollectionPages({
					path: {uuid: collectionUuid}
				});
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					setPages([]);
					return;
				}
				setPages(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
				setPages([]);
			} finally {
				setLoading(false);
			}
			setPageOrderDirty(false);
		})();
	}, [collectionUuid, refreshCount]);

	const handleItemMove = useCallback(
		(item: api.CollectionPage, toPosition: number) => {
			if (pages === null) return;
			const newPages = [...pages];
			const fromPosition = newPages.findIndex(page => page.uuid === item.uuid);
			newPages.splice(toPosition, 0, ...newPages.splice(fromPosition, 1));
			for (let i = 0; i <= Math.max(fromPosition, toPosition); i++) {
				if (newPages[i].position !== i) {
					newPages[i] = {
						...newPages[i],
						position: i
					};
				}
			}
			setPages(newPages);
			setPageOrderDirty(true);
		},
		[pages]
	);

	const handleSaveOrderClick = useCallback(async () => {
		if (pages === null) return;
		const pageOrder = pages.filter(page => page.position !== undefined).map(page => page.uuid);
		try {
			setError(null);
			setLoading(true);
			const res = await api.updateCollectionPageOrder({
				path: {uuid: collectionUuid},
				body: {page_order: pageOrder}
			});
			if (res.error) {
				setError(res.error.error ?? `Error ${res.response.status}`);
				return;
			}
			setPages(res.data);
			setPageOrderDirty(false);
		} catch (err: any) {
			setError(err.message ?? err.toString());
		} finally {
			setLoading(false);
		}
	}, [pages, collectionUuid]);

	const canResetOrder = useMemo(() => pages?.find(page => page.position !== undefined) !== undefined, [pages]);

	const handleResetOrderClick = useCallback(() => {
		if (pages === null) return;
		const newPages = [...pages];
		let changed = false;
		for (let i = 0; i < newPages.length; i++) {
			if (newPages[i].position === undefined) continue;
			newPages[i] = {
				...newPages[i],
				position: undefined
			};
			changed = true;
		}
		if (!changed) return;
		setPages(newPages);
		setPageOrderDirty(true);
	}, [pages]);

	return (
		<>
			<div className="header-with-buttons">
				<h3>Pages</h3>
				<div role="group">
					<button
						type="button"
						disabled={loading || !pageOrderDirty}
						aria-busy={loading}
						onClick={handleSaveOrderClick}
					>
						Save order
					</button>
					<button
						type="button"
						className="secondary"
						disabled={loading || !canResetOrder}
						onClick={handleResetOrderClick}
					>
						Reset
					</button>
				</div>
			</div>
			<ErrorAlert error={error} />
			<div className="overflow-auto">
				<table>
					<thead>
						<tr>
							<th style={{width: 0}}>Position</th>
							<th>Path</th>
							<th style={{width: 0}}>Language</th>
							<th>Title</th>
							<th style={{width: 0}}>Published</th>
						</tr>
					</thead>
					<tbody>
						{pages === null ? (
							<tr>
								<td colSpan={5}>Loading...</td>
							</tr>
						) : pages.length === 0 ? (
							<tr>
								<td colSpan={5}>No pages found</td>
							</tr>
						) : (
							pages.map((page, i) => (
								<CollectionPageListRow
									key={page.uuid}
									position={i}
									item={page}
									itemCount={pages.length}
									onMove={handleItemMove}
								/>
							))
						)}
					</tbody>
				</table>
			</div>
		</>
	);
};
