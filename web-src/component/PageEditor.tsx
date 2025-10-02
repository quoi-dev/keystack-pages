import {type RefObject, useCallback, useEffect, useMemo, useRef} from "react";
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
	syncFnRef?: RefObject<(() => boolean) | null>;
	resetFnRef?: RefObject<((value: string) => void) | null>;
}

export const PageEditor = <TFieldValues extends FieldValues>({
	control,
	name,
	id,
	disabled,
	syncFnRef,
	resetFnRef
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
		editorRef.current?.setReadOnly(disabled ?? false);
	}, [disabled]);

	const sync = useCallback((): boolean => {
		let value = editorRef.current?.value ?? "";
		if (value === "<p><br></p>") {
			value = "";
		}
		if (field.value !== value) {
			field.onChange(value);
			return true;
		} else {
			return false;
		}
	}, [field]);

	if (syncFnRef) {
		syncFnRef.current = sync;
	}

	const handleBlur = useCallback(() => {
		sync();
		field.onBlur();
	}, [field, sync]);

	const reset = useCallback((value: string) => {
		editorRef.current?.setEditorValue(value);
		editorRef.current?.history.clear();
	}, []);

	if (resetFnRef) {
		resetFnRef.current = reset;
	}

	return (
		<JoditEditor
			editorRef={handleEditorRef}
			id={id}
			config={config as any /* Avoid infinite type recursion */}
			tabIndex={1}
			onBlur={handleBlur}
		/>
	);
};
