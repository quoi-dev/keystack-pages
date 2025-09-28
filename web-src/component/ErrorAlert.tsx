import React from "react";

export interface ErrorAlertProps {
	error?: string | null;
}

export const ErrorAlert: React.FC<ErrorAlertProps> = ({error}) => {
	return error !== null && error !== undefined ? <div className="box bad">{error}</div> : null;
};
