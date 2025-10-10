import React, {type PropsWithChildren, useCallback, useState} from "react";
import {Dialog} from "./Dialog.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";

export interface ConfirmDialogProps extends PropsWithChildren {
	id: string;
	title: string;
	confirmText: string;
	cancelText?: string;
	onOpen?: () => void;
	onConfirm: () => PromiseLike<void> | void;
	onClose?: () => void;
}

export const ConfirmDialog: React.FC<ConfirmDialogProps> = ({
	id,
	title,
	children,
	confirmText,
	cancelText,
	onOpen,
	onConfirm,
	onClose
}) => {
	const ref = useDialogRef(id);
	const [loading, setLoading] = useState(false);
	const [error, setError] = useState<string | null>(null);

	const handleOpen = useCallback(() => {
		setError(null);
		onOpen?.();
	}, [onOpen]);

	const handleConfirmClick = useCallback(async () => {
		try {
			setError(null);
			setLoading(true);
			await onConfirm();
			ref.current?.close();
		} catch (err: any) {
			setError(err.message ?? err.toString());
		} finally {
			setLoading(false);
		}
	}, [onConfirm]);

	const handleCancelClick = useCallback(() => {
		ref.current?.close();
	}, []);

	const handleClose = useCallback(() => {
		setError(null);
		onClose?.();
	}, [onClose]);

	return (
		<Dialog id={id} title={title} error={error} onOpen={handleOpen} onClose={handleClose}>
			{children}
			<footer>
				<button disabled={loading} aria-busy={loading} onClick={handleConfirmClick}>
					{confirmText}
				</button>
				<button className="secondary" disabled={loading} onClick={handleCancelClick}>
					{cancelText ?? "Cancel"}
				</button>
			</footer>
		</Dialog>
	);
};
