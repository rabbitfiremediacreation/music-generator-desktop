// @vitest-environment happy-dom
import { spyOnCanvas2D } from "../../test-canvas";
import { afterEach, expect, it, vi } from "vitest";
import { prepareFrame } from "./scene-images";

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const photo = new File(["photo"], "image.png", { type: "image/png" });

function setup(width: number, height: number) {
  const bitmap = { width, height, close: vi.fn() };
  vi.stubGlobal("createImageBitmap", vi.fn().mockResolvedValue(bitmap));
  const context = { drawImage: vi.fn(), fillRect: vi.fn() };
  spyOnCanvas2D().mockReturnValue(context as unknown as CanvasRenderingContext2D);
  const encode = vi.spyOn(HTMLCanvasElement.prototype, "toDataURL");
  return { context, bitmap, encode };
}

it("limits both dimensions and tries a smaller JPEG before handing the frame to the app", async () => {
  const { context, bitmap, encode } = setup(1080, 1920);
  encode.mockReturnValueOnce("data:image/jpeg;base64," + "A".repeat(131076))
    .mockReturnValueOnce("data:image/jpeg;base64,ABCD");
  expect(await prepareFrame(photo)).toBe("ABCD");
  expect(context.drawImage).toHaveBeenCalledWith(bitmap, 0, 0, 288, 512);
  expect(encode).toHaveBeenCalledTimes(2);
  expect(bitmap.close).toHaveBeenCalledOnce();
});

it("rejects tiny frames and unsupported formats without retaining decoded pixels", async () => {
  const { bitmap, encode } = setup(16, 1024);
  await expect(prepareFrame(photo)).rejects.toThrow("vision_invalid_frame");
  await expect(prepareFrame(new File(["x"], "x.svg", { type: "image/svg+xml" }))).rejects.toThrow("vision_invalid_frame");
  expect(encode).not.toHaveBeenCalled();
  expect(createImageBitmap).toHaveBeenCalledOnce();
  expect(bitmap.close).toHaveBeenCalledOnce();
});

it("rejects an empty JPEG payload even when the data URL has a valid prefix", async () => {
  const { bitmap, encode } = setup(64, 64);
  encode.mockReturnValue("data:image/jpeg;base64,");
  await expect(prepareFrame(photo)).rejects.toThrow("vision_invalid_frame");
  expect(bitmap.close).toHaveBeenCalledOnce();
});
