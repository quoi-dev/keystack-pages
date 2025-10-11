import React, {type PropsWithChildren, useCallback, useRef, useState} from "react";
import type {ModalBaseProps} from "./ModalProvider.tsx";
import {Dialog} from "./Dialog.tsx";

export interface ConfirmDialogProps extends PropsWithChildren, ModalBaseProps<boolean> {
	title: string;
	confirmText: string;
	cancelText?: string;
	onConfirm: () => PromiseLike<void> | void;
}

export const ConfirmDialog: React.FC<ConfirmDialogProps> = ({
	title,
	children,
	confirmText,
	cancelText,
	onConfirm,
	onResult
}) => {
	const ref = useRef<HTMLDialogElement>(null);
	const [loading, setLoading] = useState(false);
	const [error, setError] = useState<string | null>(null);

	const handleConfirmClick = useCallback(async () => {
		try {
			setError(null);
			setLoading(true);
			await onConfirm();
			onResult?.(true);
			ref.current?.close();
		} catch (err: any) {
			setError(err.message ?? err.toString());
		} finally {
			setLoading(false);
		}
	}, [onConfirm, onResult]);

	const handleCancelClick = useCallback(() => {
		ref.current?.close();
	}, []);

	const handleModalClose = useCallback(() => {
		onResult?.(false);
	}, [onResult]);

	return (
		<Dialog ref={ref} title={title} error={error} onResult={handleModalClose}>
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
