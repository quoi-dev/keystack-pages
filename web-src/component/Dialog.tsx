import React, {type PropsWithChildren, useCallback, useEffect, useRef} from "react";
import {createPortal} from "react-dom";
import {ErrorAlert} from "./ErrorAlert.tsx";
import type {ModalBaseProps} from "./ModalProvider.tsx";

export interface DialogProps extends PropsWithChildren, ModalBaseProps<undefined> {
	title: string;
	error?: string | null;
}

export const Dialog = React.forwardRef<HTMLDialogElement, DialogProps>(({title, error, onResult, children}, ref) => {
	const dialogRef = useRef<HTMLDialogElement>(null);

	useEffect(() => {
		dialogRef.current?.showModal();
	}, []);

	const handleClose = useCallback(() => {
		onResult?.(undefined);
	}, [onResult]);

	const handleRef = useCallback(
		(elem: HTMLDialogElement | null) => {
			dialogRef.current = elem;
			if (ref !== undefined && ref !== null) {
				if (ref instanceof Function) {
					ref(elem);
				} else {
					ref.current = elem;
				}
			}
		},
		[ref]
	);

	return createPortal(
		<dialog ref={handleRef} onClose={handleClose}>
			<article>
				<header>{title}</header>
				<ErrorAlert error={error} />
				{children}
			</article>
		</dialog>,
		document.body
	);
});
