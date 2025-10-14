import "ckeditor5/ckeditor5.css";
import {type RefObject, useCallback, useMemo, useRef} from "react";
import {type Control, type FieldValues, type Path, useController} from "react-hook-form";
import {CKEditor} from "@ckeditor/ckeditor5-react";
import {
	Alignment,
	BlockQuote,
	Bold,
	ClassicEditor,
	Code,
	CodeBlock,
	Essentials,
	FileRepository,
	FindAndReplace,
	FontBackgroundColor,
	FontColor,
	Heading,
	ImageInsertUI,
	ImageUpload,
	Italic,
	Link,
	List,
	MediaEmbed,
	Paragraph,
	SourceEditing,
	Strikethrough,
	Subscript,
	Superscript,
	Table,
	Underline,
	Image,
	type EditorConfig,
	ImageToolbar,
	ImageCaption,
	ImageResize,
	ImageStyle,
	LinkImage
} from "ckeditor5";
import {ImageUploaderPlugin} from "../ckeditor-plugin/ImageUploaderPlugin.ts";
import {CollectionsPlugin} from "../ckeditor-plugin/CollectionsPlugin.ts";
import {useShowModal} from "./ModalProvider.tsx";
import {useParams} from "react-router";
import {useCollections} from "../hook/useCollections.ts";
import {ReadMorePlugin} from "../ckeditor-plugin/ReadMorePlugin.ts";
import {LanguageToolPlugin} from "../ckeditor-plugin/LanguageToolPlugin.ts";
import * as api from "../client";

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
	const showModal = useShowModal();
	const {field} = useController({control, name});
	const editorRef = useRef<ClassicEditor>(null);
	const deferredDataRef = useRef<string>(null);
	const {siteUuid} = useParams<"siteUuid">();
	if (siteUuid === undefined) {
		throw new Error("missing siteUuid");
	}
	const {observable: collections} = useCollections(siteUuid);

	const handleReady = useCallback((editor: ClassicEditor) => {
		editorRef.current = editor;
		if (deferredDataRef.current !== null) {
			editor.setData(deferredDataRef.current);
			deferredDataRef.current = null;
		}
	}, []);

	const reset = useCallback((value: string) => {
		if (editorRef.current) {
			editorRef.current?.setData(value);
		} else {
			deferredDataRef.current = value;
		}
	}, []);

	const sync = useCallback(() => {
		let data = editorRef.current !== null ? editorRef.current.getData() : (deferredDataRef.current ?? "");
		if (data !== field.value) {
			field.onChange(data);
			return true;
		}
		return false;
	}, [field]);

	const handleBlur = useCallback(() => {
		sync();
		field.onBlur();
	}, [field, sync]);

	if (resetFnRef) {
		resetFnRef.current = reset;
	}
	if (syncFnRef) {
		syncFnRef.current = sync;
	}

	const config = useMemo<EditorConfig>(
		() => ({
			licenseKey: "GPL",
			plugins: [
				Essentials,
				Heading,
				Paragraph,
				Bold,
				Italic,
				Underline,
				Strikethrough,
				Alignment,
				List,
				Table,
				Code,
				CodeBlock,
				Link,
				Image,
				ImageUpload,
				MediaEmbed,
				SourceEditing,
				FindAndReplace,
				BlockQuote,
				FontColor,
				FontBackgroundColor,
				Subscript,
				Superscript,
				FileRepository,
				ImageInsertUI,
				ImageToolbar,
				ImageCaption,
				ImageResize,
				ImageStyle,
				LinkImage,
				ImageUploaderPlugin,
				CollectionsPlugin,
				ReadMorePlugin,
				LanguageToolPlugin
			],
			toolbar: {
				items: [
					"heading",
					"|",
					"bold",
					"italic",
					"underline",
					{
						label: "More text styles",
						icon: "threeVerticalDots",
						items: ["strikethrough", "superscript", "subscript", "fontColor", "fontBackgroundColor"]
					},
					"|",
					"bulletedList",
					"numberedList",
					"alignment",
					"|",
					"link",
					"imageUpload",
					"mediaEmbed",
					"blockQuote",
					"code",
					"codeBlock",
					"insertTable",
					"readMore",
					"collection",
					"|",
					"undo",
					"redo",
					"findAndReplace",
					"sourceEditing"
				],
				shouldNotGroupWhenFull: true
			},
			link: {
				addTargetToExternalLinks: true
			},
			image: {
				toolbar: [
					"imageTextAlternative",
					"toggleImageCaption",
					"imageStyle:inline",
					"imageStyle:block",
					"imageStyle:alignLeft",
					"imageStyle:alignRight",
					"linkImage"
				]
			},
			codeBlock: {
				languages: [
					{language: "plaintext", label: "Plain text", class: ""},
					{language: "bash", label: "Bash"},
					{language: "cmake", label: "CMake"},
					{language: "c", label: "C"},
					{language: "cpp", label: "C++"},
					{language: "css", label: "CSS"},
					{language: "diff", label: "Diff"},
					{language: "docker", label: "Docker"},
					{language: "glsl", label: "GLSL"},
					{language: "gradle", label: "Gradle"},
					{language: "groovy", label: "Groovy"},
					{language: "handlebars", label: "Handlbars"},
					{language: "ini", label: "INI"},
					{language: "java", label: "Java"},
					{language: "javascript", label: "JavaScript"},
					{language: "json", label: "JSON"},
					{language: "kotlin", label: "Kotlin"},
					{language: "lua", label: "Lua"},
					{language: "makefile", label: "Makefile"},
					{language: "powershell", label: "PowerShell"},
					{language: "properties", label: "Properties"},
					{language: "protobuf", label: "ProtoBuf"},
					{language: "python", label: "Python"},
					{language: "rust", label: "Rust"},
					{language: "shell", label: "Shell"},
					{language: "sql", label: "SQL"},
					{language: "svg", label: "SVG"},
					{language: "typescript", label: "TypeScript"},
					{language: "html", label: "HTML"},
					{language: "wgsl", label: "WGSL"},
					{language: "xml", label: "XML"},
					{language: "yaml", label: "YAML"}
				]
			},
			collections: {
				getCollections: () => collections,
				showModal
			},
			languageTool: {
				checkFn: async req => {
					const res = await api.languageToolCheck({body: req});
					if (res.error) {
						throw new Error(res.error.error ?? `Error ${res.response.status}`);
					}
					return res.data;
				}
			}
		}),
		[collections]
	);

	return (
		<CKEditor
			editor={ClassicEditor}
			config={config}
			id={id}
			disabled={disabled}
			onReady={handleReady}
			onBlur={handleBlur}
		/>
	);
};
