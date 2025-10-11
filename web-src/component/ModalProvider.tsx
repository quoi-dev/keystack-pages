import React, {createContext, type PropsWithChildren, useCallback, useContext, useMemo, useState} from "react";

export interface ModalBaseProps<T> {
	onResult?: (res: T) => void;
}

interface ModalItem<T, P extends ModalBaseProps<T>> {
	uuid: string;
	component: React.ComponentType<P>;
	props: P;
	callback: (res: T) => void;
}

export type ShowModalFunction = <P extends ModalBaseProps<any>>(
	component: React.ComponentType<P>,
	props?: Omit<P, "onResult">
) => Promise<P extends ModalBaseProps<infer T> ? T : never>;

interface ModalContextData {
	showModal: ShowModalFunction;
}

const ModalContext = createContext<ModalContextData>({
	showModal: () => new Promise(() => {})
});

export const ModalProvider: React.FC<PropsWithChildren> = ({children}) => {
	const [modals, setModals] = useState<ModalItem<any, any>[]>([]);

	const showModal = useCallback<ShowModalFunction>(
		(component, props) =>
			new Promise(resolve => {
				let resolved = false;
				setModals(modals => {
					const uuid = crypto.randomUUID();
					return [
						...modals,
						{
							uuid,
							component,
							props,
							callback: res => {
								if (resolved) return;
								resolved = true;
								setModals(modals => modals.filter(modal => modal.uuid !== uuid));
								resolve(res);
							}
						}
					];
				});
			}),
		[]
	);

	const ctx = useMemo<ModalContextData>(
		() => ({
			showModal
		}),
		[showModal]
	);

	return (
		<ModalContext.Provider value={ctx}>
			{children}
			{modals.map(({uuid, component: Component, props, callback}) => (
				<Component key={uuid} {...props} onResult={callback} />
			))}
		</ModalContext.Provider>
	);
};

export const useShowModal = (): ShowModalFunction => {
	const ctx = useContext(ModalContext);
	return ctx.showModal;
};
