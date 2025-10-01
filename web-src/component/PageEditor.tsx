import {useCallback, useEffect, useMemo, useRef} from "react";
import {useController, type Control, type FieldValues, type Path} from "react-hook-form";
import type {DeepPartial, IJodit} from "jodit/types/types";
import type {Config} from "jodit/config";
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
	const editorRef = useRef<IJodit>(null);
	const {field} = useController({control, name});

	const config = useMemo(
		(): DeepPartial<Config> => ({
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
		[]
	);

	const handleEditorRef = useCallback(
		(editor: IJodit) => {
			editorRef.current = editor;
			editor.events.fire("change"); // Trigger placeholder hiding and word count recalculation
			editor.setReadOnly(disabled ?? false);
		},
		[disabled]
	);

	useEffect(() => {
		editorRef?.current?.setReadOnly(disabled ?? false);
	}, [disabled]);

	return (
		<JoditEditor
			editorRef={handleEditorRef}
			id={id}
			config={config as any /* Avoid infinite type recursion */}
			tabIndex={1}
			value={field.value ?? ""}
			onChange={field.onChange}
			onBlur={field.onBlur}
		/>
	);
};
