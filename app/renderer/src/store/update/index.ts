import { createSlice, type PayloadAction } from "@reduxjs/toolkit";
import type { UpdateState } from "updates/api";

/** A copy of what the app's Rust side knows (see app/tauri/src/updater.rs). */
const initialState: UpdateState = {
  status: "idle",
  version: null,
  size: null,
  received: 0,
};

const updateSlice = createSlice({
  name: "update",
  initialState,
  reducers: {
    setUpdateState(_state, action: PayloadAction<UpdateState>) {
      return action.payload;
    },
  },
});

export const { setUpdateState } = updateSlice.actions;

export default updateSlice.reducer;
