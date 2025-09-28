import React, {type PropsWithChildren, useCallback, useState} from "react";
import classNames from "classnames";
import {Dialog, type DialogColorVariant} from "./Dialog.tsx";
import {useDialogRef} from "./DialogRefProvider.tsx";

export type ButtonColorVariant = "info" | "ok" | "warn" | "bad";

export interface ConfirmDialogProps extends PropsWithChildren {
	id: string;
	title: string;
	color?: DialogColorVariant;
	confirmText: string;
	confirmColor?: ButtonColorVariant;
	cancelText?: string;
	cancelColor?: ButtonColorVariant;
	onOpen?: () => void;
	onConfirm: () => PromiseLike<void> | void;
	onClose?: () => void;
}

export const ConfirmDialog: React.FC<ConfirmDialogProps> = ({
	id,
	title,
	color,
	children,
	confirmText,
	confirmColor,
	cancelText,
	cancelColor,
	onOpen,
	onConfirm,
	onClose
}) => {
	const ref = useDialogRef(id);
	const [loading, setLoading] = useState(false);
	const [error, setError] = useState<string | null>(null);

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

	return (
		<Dialog id={id} title={title} error={error} color={color} onOpen={onOpen} onClose={onClose}>
			{children}
			<section className="tool-bar">
				<button className={classNames("<big>", confirmColor)} disabled={loading} onClick={handleConfirmClick}>
					{confirmText}
				</button>
				<button className={classNames("<big>", cancelColor)} disabled={loading} onClick={handleCancelClick}>
					{cancelText ?? "Cancel"}
				</button>
			</section>
		</Dialog>
	);
};
