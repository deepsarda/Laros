import mongoose from "mongoose";

const habits = mongoose.model("Habit", new mongoose.Schema({ owner: String, id: String, json: String, done: [String] }));
const devices = mongoose.model("Device", new mongoose.Schema({ owner: String, endpoint: String, json: String }));

export const habitsOf = async (owner: string) => (await habits.find({ owner })).map((h) => ({ ...JSON.parse(h.json!), done: h.done }));
export const mark = async (owner: string, id: string, day: string, done: boolean) => {
  await habits.updateOne({ owner, id }, done ? { $addToSet: { done: day } } : { $pull: { done: day } });
};
export const add = async (owner: string, json: string) => {
  await habits.updateOne({ owner, id: JSON.parse(json).id }, { $setOnInsert: { json, done: [] } }, { upsert: true });
};
export const devicesOf = async (owner: string) => (await devices.find({ owner })).map((d) => JSON.parse(d.json!));
export const saveDevice = async (owner: string, json: string) => {
  await devices.updateOne({ owner, endpoint: JSON.parse(json).endpoint }, { json }, { upsert: true });
};
export const forget = async (owner: string, endpoint: string) => {
  await devices.deleteOne({ owner, endpoint });
};
export const owners = async (): Promise<string[]> => devices.distinct("owner");
