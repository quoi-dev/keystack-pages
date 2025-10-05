import React, {useCallback, useEffect, useState} from "react";
import {type Control, type FieldPath, type FieldValues, useController} from "react-hook-form";
import * as api from "../client";

export interface SiteSelectProps<T extends FieldValues> {
	control: Control<T>;
	name: FieldPath<T>;
	id?: string;
	disabled?: boolean;
	required?: boolean;
	sites?: api.Site[] | null;
}

export const SiteSelect = <T extends FieldValues>({
	control,
	name,
	id,
	disabled,
	required,
	sites
}: SiteSelectProps<T>) => {
	const {field} = useController({
		name,
		control,
		rules: required ? {required: true} : undefined
	});
	const [fetchedSites, setFetchedSites] = useState<api.Site[] | null>(null);
	const [error, setError] = useState<string | null>(null);

	useEffect(() => {
		if (sites !== undefined) {
			setError(null);
			return;
		}
		(async () => {
			try {
				setError(null);
				const res = await api.getAllSites();
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					setFetchedSites([]);
					return;
				}
				setFetchedSites(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
				setFetchedSites([]);
			}
		})();
	}, [sites]);

	const handleChange = useCallback(
		(evt: React.ChangeEvent<HTMLSelectElement>) => {
			field.onChange(evt.target.value);
		},
		[field]
	);

	const handleBlur = useCallback(() => {
		field.onBlur();
	}, [field]);

	const effectiveSites = sites !== undefined ? sites : fetchedSites;

	return (
		<select
			id={id}
			ref={field.ref}
			value={field.value ?? ""}
			onChange={handleChange}
			onBlur={handleBlur}
			required={required}
			disabled={disabled || !effectiveSites?.length}
		>
			{error !== null && <option value="">{error}</option>}
			{effectiveSites?.map(site => (
				<option key={site.uuid} value={site.uuid}>
					{site.domain}
				</option>
			))}
		</select>
	);
};
