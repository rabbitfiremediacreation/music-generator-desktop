import { insertDelay, type InsertCommand, type InsertMessage, type InsertSpec, type Transport } from "./insert";

export interface InsertRoute extends InsertSpec {
  process: (audio: ArrayBuffer) => Promise<ArrayBuffer>;
  late: (delayed: boolean) => void;
  fail: (cause: unknown) => void;
}

/** Give both audio backends the same serialized route to the native effect. */
export class InsertBridge {
  private route?: InsertRoute;
  private pending = Promise.resolve();
  private epoch = 0;
  limiter = 0;

  constructor(private rate: number, private send: (command: InsertCommand) => void) {}

  latency = () => (this.limiter + (this.route ? insertDelay(this.rate, this.route) : 0)) / this.rate;

  transport = (clock: Transport) => {
    this.route?.late(false);
    this.send({ transport: clock });
  };

  connect = (route?: InsertRoute) => {
    if (this.route === route) return;
    if (this.route?.request !== route?.request) this.pending = Promise.resolve();
    this.route = route;
    route?.late(false);
    this.send({ insert: route ? { request: route.request, latency: route.latency } : null });
  };

  receive = (message: InsertMessage) => {
    const route = this.route;
    if (!route) return;
    if ("late" in message) return route.late(message.late);
    if (route.request !== message.request) return;
    this.epoch = message.epoch;
    const valid = () => this.route === route && message.epoch === this.epoch;
    this.pending = this.pending.then(async () => {
      if (!valid()) return;
      const audio = await route.process(message.audio);
      if (valid()) this.send({ ...message, audio });
    }).catch(error => {
      if (valid()) route.fail(error);
    });
  };
}
