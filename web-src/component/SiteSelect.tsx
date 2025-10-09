import React, {useCallback} from "react";
import {type Control, type FieldPath, type FieldValues, useController} from "react-hook-form";
import {useSites} from "../hook/useSites.ts";

export interface SiteSelectProps<T extends FieldValues> {
	control: Control<T>;
	name: FieldPath<T>;
	id?: string;
	disabled?: boolean;
	required?: boolean;
}

export const SiteSelect = <T extends FieldValues>({control, name, id, disabled, required}: SiteSelectProps<T>) => {
	const {field} = useController({
		name,
		control,
		rules: required ? {required: true} : undefined
	});
	const {data: sites, loading, error} = useSites();

	const handleChange = useCallback(
		(evt: React.ChangeEvent<HTMLSelectElement>) => {
			field.onChange(evt.target.value);
		},
		[field]
	);

	const handleBlur = useCallback(() => {
		field.onBlur();
	}, [field]);

	return (
		<select
			id={id}
			ref={field.ref}
			value={field.value ?? ""}
			onChange={handleChange}
			onBlur={handleBlur}
			required={required}
			disabled={disabled || loading || !sites?.length}
		>
			{error !== undefined && <option value="">{error}</option>}
			{sites?.map(site => (
				<option key={site.uuid} value={site.uuid}>
					{site.domain}
				</option>
			))}
		</select>
	);
};
