import React, {useCallback, useEffect, useState} from "react";
import {useController, type Control, type FieldValues, type Path} from "react-hook-form";
import * as api from "../client";

export interface SiteSelectProps<TFieldValues extends FieldValues> {
	control: Control<TFieldValues>;
	name: Path<TFieldValues>;
	id?: string;
	className?: string;
	disabled?: boolean;
}

export const SiteSelect = <TFieldValues extends FieldValues>({
	control,
	name,
	id,
	className,
	disabled
}: SiteSelectProps<TFieldValues>) => {
	const {field} = useController({control, name});
	const [sites, setSites] = useState<api.Site[] | null>(null);
	const [error, setError] = useState<string | null>(null);
	const [loading, setLoading] = useState(false);

	useEffect(() => {
		(async () => {
			try {
				setLoading(true);
				setError(null);
				const res = await api.getAllSites();
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					return;
				}
				setSites(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
			} finally {
				setLoading(false);
			}
		})();
	}, []);

	useEffect(() => {
		if (sites !== null && sites.length === 0 && field.value !== undefined) {
			field.onChange(undefined);
		}
	}, [sites, field]);

	const handleChange = useCallback(
		(evt: React.ChangeEvent<HTMLSelectElement>) => {
			field.onChange(evt.target.value === "" ? undefined : evt.target.value);
		},
		[field]
	);

	return (
		<>
			<select
				id={id}
				className={className}
				value={field.value ?? ""}
				onChange={handleChange}
				onBlur={field.onBlur}
				ref={field.ref}
				disabled={loading || sites === null || sites.length === 0 || disabled}
				required
			>
				{error !== null && (
					<option value="" disabled>
						{error}
					</option>
				)}
				{sites?.map(site => (
					<option key={site.uuid} value={site.uuid}>
						{site.domain}
					</option>
				))}
			</select>
		</>
	);
};
