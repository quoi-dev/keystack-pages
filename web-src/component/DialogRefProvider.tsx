import React, {createContext, createRef, type PropsWithChildren, type RefObject, useContext, useRef} from "react";

interface DialogRefContextData {
	refs: Record<string, RefObject<HTMLDialogElement | null>>;
}

const DialogRefContext = createContext<DialogRefContextData>({
	refs: {}
});

export const DialogRefProvider: React.FC<PropsWithChildren> = ({children}) => {
	const ctx = useRef<DialogRefContextData>({
		refs: {}
	});

	return <DialogRefContext.Provider value={ctx.current}>{children}</DialogRefContext.Provider>;
};

export const useDialogRef = (id: string): RefObject<HTMLDialogElement | null> => {
	const ctx = useContext(DialogRefContext);
	let ref = ctx.refs[id];
	if (ref === undefined) {
		ref = createRef();
		ctx.refs[id] = ref;
	}
	return ref;
};
