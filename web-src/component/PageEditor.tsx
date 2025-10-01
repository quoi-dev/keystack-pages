import {useCallback, useMemo} from "react";
import {useController, type Control, type FieldValues, type Path} from "react-hook-form";
import JoditEditor from "jodit-react";
import * as api from "../client";
import {OAUTH_ACCESS_TOKEN_KEY} from "./AuthProvider.tsx";

interface PageEditorProps<TFieldValues extends FieldValues> {
	control: Control<TFieldValues>;
	name: Path<TFieldValues>;
	id?: string;
	disabled?: boolean;
}

export const PageEditor = <TFieldValues extends FieldValues>({
	control,
	name,
	id,
	disabled
}: PageEditorProps<TFieldValues>) => {
	const {field} = useController({control, name});

	const config = useMemo(
		() => ({
			readonly: disabled,
			uploader: {
				url: "/api/upload",
				headers: async () => {
					await api.getMyDetails(); // Ensure token validity
					return {
						Authorization: `Bearer ${localStorage.getItem(OAUTH_ACCESS_TOKEN_KEY)}`
					};
				},
				filesVariableName: () => "file",
				isSuccess: (res: any) => res.url !== undefined,
				getMessage: (res: any) => (res.error !== undefined ? res.error.message : undefined),
				process: (res: any) => ({
					messages: res.error !== undefined ? [res.error] : undefined,
					files: res.url !== undefined ? [res.url] : [],
					isImages: res.url !== undefined ? [true] : [],
					baseurl: location.origin
				})
			}
		}),
		[disabled]
	);

	const handleBlur = useCallback(
		(newContent: string) => {
			field.onChange(newContent);
			field.onBlur();
		},
		[field]
	);

	return <JoditEditor id={id} config={config} tabIndex={1} value={field.value} onBlur={handleBlur} />;
};
