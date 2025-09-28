import React, {type PropsWithChildren, useEffect} from "react";
import {createPortal} from "react-dom";
import classNames from "classnames";
import {useDialogRef} from "./DialogRefProvider.tsx";
import {ErrorAlert} from "./ErrorAlert.tsx";

export type DialogColorVariant = "info" | "ok" | "warn" | "bad";

export interface DialogProps extends PropsWithChildren {
	id: string;
	title: string;
	color?: DialogColorVariant;
	error?: string | null;
	onOpen?: () => void;
	onClose?: () => void;
}

export const Dialog: React.FC<DialogProps> = ({id, title, color, error, children, onOpen, onClose}) => {
	const ref = useDialogRef(id);

	useEffect(() => {
		const dialog = ref.current;
		if (!dialog) return;

		const showFn = dialog.show.bind(dialog);
		dialog.show = () => {
			onOpen?.();
			showFn();
		};
		const showModalFn = dialog.showModal.bind(dialog);
		dialog.showModal = () => {
			onOpen?.();
			showModalFn();
		};
		const showPopoverFn = dialog.showPopover?.bind(dialog);
		if (showPopoverFn) {
			dialog.showPopover = () => {
				onOpen?.();
				showPopoverFn();
			};
		}

		return () => {
			dialog.show = showFn;
			dialog.showModal = showModalFn;
			if (showPopoverFn) {
				dialog.showPopover = showPopoverFn;
			}
		};
	}, [onOpen, onClose]);

	return createPortal(
		<dialog ref={ref} className={classNames("box", "flex-column", color)} onClose={onClose}>
			<h3>{title}</h3>
			<ErrorAlert error={error} />
			{children}
		</dialog>,
		document.body,
		id
	);
};
