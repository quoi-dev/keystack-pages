import React, {
	createContext,
	type PropsWithChildren,
	type RefObject,
	useCallback,
	useContext,
	useEffect,
	useMemo,
	useRef,
	useState
} from "react";
import {Observable, Subject} from "rxjs";

export type SharedData<T> =
	| {
			data: T;
			error: undefined;
			loading: false;
			useCount: RefObject<number>;
			observable: Observable<T>;
	  }
	| {
			data: undefined;
			error: string;
			loading: false;
			useCount: RefObject<number>;
			observable: Observable<T>;
	  }
	| {
			data: undefined;
			error: undefined;
			loading: true;
			useCount: RefObject<number>;
			observable: Observable<T>;
	  };

interface SharedDataContextData {
	getData: (key: string) => SharedData<any> | undefined;
	setData: (key: string, value: SharedData<any>) => void;
	clearData: (key: string) => void;
}

const SharedDataContext = createContext<SharedDataContextData>({
	getData: () => undefined,
	setData: () => {},
	clearData: () => {}
});

export const SharedDataProvider: React.FC<PropsWithChildren> = ({children}) => {
	const [data, setData] = useState<Record<string, any>>({});
	const pendingDataRef = useRef<Record<string, any>>({});
	const setDataTimeoutRef = useRef<number>(null);

	useEffect(() => {
		pendingDataRef.current = {...data};
	}, [data]);

	const getDataFn = useCallback(
		(key: string) => {
			return pendingDataRef.current[key];
		},
		[data]
	);

	const setDataFn = useCallback((key: string, value: any) => {
		pendingDataRef.current[key] = value;
		if (setDataTimeoutRef.current === null) {
			setDataTimeoutRef.current = setTimeout(() => {
				setDataTimeoutRef.current = null;
				setData(pendingDataRef.current);
			}, 0);
		}
	}, []);

	const clearDataFn = useCallback((key: string) => {
		pendingDataRef.current[key] = undefined;
		if (setDataTimeoutRef.current === null) {
			setDataTimeoutRef.current = setTimeout(() => {
				setDataTimeoutRef.current = null;
				setData(pendingDataRef.current);
			}, 0);
		}
	}, []);

	const ctx = useMemo<SharedDataContextData>(
		() => ({
			getData: getDataFn,
			setData: setDataFn,
			clearData: clearDataFn
		}),
		[getDataFn, setDataFn, clearDataFn]
	);

	return <SharedDataContext.Provider value={ctx}>{children}</SharedDataContext.Provider>;
};

export const useSharedData = <T,>(loader: () => PromiseLike<T> | T, key?: string): SharedData<T> => {
	const {getData, setData, clearData} = useContext(SharedDataContext);

	key ??= loader.name;
	let value = getData(key) as SharedData<T> | undefined;
	if (value === undefined) {
		value = {
			loading: true,
			data: undefined,
			error: undefined,
			useCount: {current: 0},
			observable: new Subject<T>()
		};
		setData(key, value);
	}
	const useCount = value.useCount;

	useEffect(() => {
		useCount.current++;

		if (useCount.current === 1) {
			(async () => {
				try {
					const result = await loader();
					if (value.useCount.current > 0) {
						setData(key, {
							loading: false,
							data: result,
							error: undefined,
							useCount: value.useCount,
							observable: value.observable
						});
					}
					(value.observable as Subject<T>).next(result);
				} catch (err: any) {
					if (value.useCount.current > 0) {
						setData(key, {
							loading: false,
							data: undefined,
							error: err.message ?? err.toString(),
							useCount: value.useCount,
							observable: value.observable
						});
					}
					(value.observable as Subject<T>).error(err);
				}
			})();
		}

		return () => {
			useCount.current--;
			if (useCount.current === 0) {
				setTimeout(() => {
					if (useCount.current === 0) {
						const newData = getData(key);
						if (newData?.useCount === useCount) {
							clearData(key);
						}
					}
				}, 0);
			}
		};
	}, [key, useCount]);

	return value;
};
