set breakpoint pending on
# Capture the call stack at the first validation messages, before the asynchronous driver fault.
python
import gdb
class ValidationLog(gdb.Breakpoint):
    count = 0
    def stop(self):
        try:
            n = int(gdb.parse_and_eval("$rdx"))
            if n < 32 or n > 1048576:
                return False
            line = gdb.selected_inferior().read_memory(int(gdb.parse_and_eval("$rsi")), min(n, 2000)).tobytes()
            if b"VUID-VkWriteDescriptorSet" in line:
                self.count += 1
                print("Validation stack",self.count)
                gdb.execute("bt 18")
                if self.count >= 8:
                    self.enabled = False
        except gdb.error:
            pass
        return False
ValidationLog("__libc_write")
end
run
