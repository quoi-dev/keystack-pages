import React, {useCallback, useEffect, useState} from "react";
import {useNavigate, useParams} from "react-router";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {PageListRow} from "./PageListRow.tsx";

const PAGE_LIST_PAGE_SIZE_KEY = "keystack-page-list-page-size";

export const PageList: React.FC = () => {
	const navigate = useNavigate();
	const {siteUuid} = useParams<"siteUuid">();
	const [error, setError] = useState<string | null>(null);
	const [items, setItems] = useState<api.Page[] | null>(null);
	const [page, setPage] = useState(0);
	const [pageSize, setPageSize] = useState(() => parseInt(localStorage.getItem(PAGE_LIST_PAGE_SIZE_KEY) ?? "10"));
	const [pageCount, setPageCount] = useState(0);
	const [totalCount, setTotalCount] = useState(0);
	const [refreshCount, setRefreshCount] = useState(0);

	useEffect(() => {
		if (siteUuid === undefined) {
			return;
		}
		(async () => {
			try {
				setError(null);
				setItems(null);
				const res = await api.getPagesBySiteUuid({
					path: {site_uuid: siteUuid},
					query: {page, page_size: pageSize}
				});
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					return;
				}
				setItems(res.data.items);
				setPageCount(res.data.page_count);
				setTotalCount(res.data.total_count);
			} catch (err: any) {
				setError(err.message ?? err.toString());
			}
		})();
	}, [siteUuid, page, pageSize, refreshCount]);

	const handleRefreshClick = useCallback(() => setRefreshCount(x => x + 1), []);

	const handleCreateClick = useCallback(() => {
		if (siteUuid === undefined) {
			return;
		}
		navigate(`/site/${siteUuid}/page/create`);
	}, [siteUuid]);

	const handlePageSizeChange = useCallback((evt: React.ChangeEvent<HTMLSelectElement>) => {
		const pageSize = parseInt(evt.target.value);
		if (isNaN(pageSize)) return;
		setPageSize(pageSize);
		setPage(0);
		localStorage.setItem(PAGE_LIST_PAGE_SIZE_KEY, pageSize.toString());
	}, []);

	const handlePageChange = useCallback((evt: React.ChangeEvent<HTMLSelectElement>) => {
		const page = parseInt(evt.target.value);
		if (isNaN(page)) return;
		setPage(page);
	}, []);

	const handleNextPageClick = useCallback(() => {
		setPage(page => Math.max(0, Math.min(page + 1, pageCount - 1)));
	}, [pageCount]);

	const handlePrevPageClick = useCallback(() => {
		setPage(page => Math.max(0, page - 1));
	}, [pageCount]);

	return (
		<>
			<div className="header-with-buttons">
				<h1>Pages</h1>
				<div role="group">
					<button onClick={handleCreateClick} disabled={siteUuid === undefined}>
						Create
					</button>
					<button onClick={handleRefreshClick} className="secondary">
						Refresh
					</button>
				</div>
			</div>
			<ErrorAlert error={error} />
			<div role="group">
				<button className="secondary" onClick={handlePrevPageClick} disabled={page <= 0}>
					&lt;
				</button>
				<select value={page} onChange={handlePageChange}>
					{Array(pageCount)
						.fill(null)
						.map((_, i) => (
							<option key={i} value={i}>
								Page {i + 1}
							</option>
						))}
				</select>
				<select value={pageSize} onChange={handlePageSizeChange}>
					{[10, 20, 30, 40, 50, 100].map(size => (
						<option key={size} value={size}>
							{size} per page
						</option>
					))}
				</select>
				<button className="secondary" onClick={handleNextPageClick} disabled={page >= pageCount - 1}>
					&gt;
				</button>
			</div>
			<div className="overflow-auto">
				<table>
					<thead>
						<tr>
							<th>Path</th>
							<th style={{width: 0}}>Language</th>
							<th>Title</th>
							<th style={{width: 0}}>Published</th>
							<th style={{width: 0, whiteSpace: "nowrap"}}>Created at</th>
						</tr>
					</thead>
					<tbody>
						{items ? (
							items.length ? (
								items.map(key => <PageListRow key={key.uuid} item={key} />)
							) : (
								<tr>
									<td colSpan={5}>No pages found</td>
								</tr>
							)
						) : (
							<tr>
								<td colSpan={5}>Loading...</td>
							</tr>
						)}
					</tbody>
					{items !== null && (
						<tfoot>
							<tr>
								<td colSpan={5} style={{textAlign: "right"}}>
									Total {totalCount} item{totalCount !== 1 ? "s" : ""}
								</td>
							</tr>
						</tfoot>
					)}
				</table>
			</div>
		</>
	);
};
