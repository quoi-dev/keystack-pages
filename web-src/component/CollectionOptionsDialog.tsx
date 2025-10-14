import type {ModalBaseProps} from "./ModalProvider.tsx";
import React, {useCallback, useRef} from "react";
import {Dialog} from "./Dialog.tsx";
import {useForm} from "react-hook-form";

export interface CollectionOptions {
	placeholder: string;
	showPublishedAt: boolean;
	showTeasers: boolean;
	pageSize: number;
}

export interface CollectionOptionsDialogProps extends ModalBaseProps<CollectionOptions | undefined> {
	options: CollectionOptions;
}

export const CollectionOptionsDialog: React.FC<CollectionOptionsDialogProps> = ({options, onResult}) => {
	const ref = useRef<HTMLDialogElement>(null);
	const formRef = useRef<HTMLFormElement>(null);
	const {register, handleSubmit} = useForm<CollectionOptions>({
		defaultValues: options
	});

	const handleSaveClick = useCallback(() => {
		formRef.current?.requestSubmit();
	}, []);

	const handleFormSubmit = useCallback(
		(evt: React.FormEvent) => {
			handleSubmit(options => {
				onResult?.(options);
				ref.current?.close();
			})(evt);
		},
		[onResult]
	);

	const handleCloseClick = useCallback(() => {
		ref.current?.close();
	}, []);

	return (
		<Dialog ref={ref} title="Collection options" onResult={onResult}>
			<form ref={formRef} onSubmit={handleFormSubmit}>
				<fieldset>
					<label htmlFor="collection-options-placeholder">Placeholder</label>
					<input id="collection-options-placeholder" type="text" {...register("placeholder")} />
				</fieldset>
				<fieldset>
					<label htmlFor="collection-options-show-published-at">Show published at</label>
					<input
						id="collection-options-show-published-at"
						type="checkbox"
						role="switch"
						{...register("showPublishedAt")}
					/>
				</fieldset>
				<fieldset>
					<label htmlFor="collection-options-show-teasers">Show teasers</label>
					<input
						id="collection-options-show-teasers"
						type="checkbox"
						role="switch"
						{...register("showTeasers")}
					/>
				</fieldset>
				<fieldset>
					<label htmlFor="collection-options-page-size">Page size</label>
					<select id="collection-options-page-size" {...register("pageSize", {valueAsNumber: true})}>
						<option value={5}>5</option>
						<option value={10}>10</option>
						<option value={15}>15</option>
						<option value={20}>20</option>
						<option value={25}>25</option>
						<option value={50}>50</option>
						<option value={100}>100</option>
						<option value={-1}>Unlimited</option>
					</select>
				</fieldset>
			</form>
			<footer>
				<button onClick={handleSaveClick}>Save</button>
				<button className="secondary" type="button" onClick={handleCloseClick}>
					Close
				</button>
			</footer>
		</Dialog>
	);
};
