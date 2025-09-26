import serial
import time

# Configure serial port (COM3, 115200 baud, 8N1)
ser = serial.Serial(
    port='COM3',
    baudrate=115200,
    parity=serial.PARITY_NONE,
    stopbits=serial.STOPBITS_ONE,
    bytesize=serial.EIGHTBITS,
    timeout=0.1  # Reduced timeout for faster reads
)

try:
    print("Connected to COM3.\n Type:\n 'on' - for led ON,\n 'off' - for led OFF,\n 'status' - get current LED state,\n 'exit' - close communication.")
    print("Press Enter to send. Responses from ESP32 will be shown.")

    # Clear initial buffer and read boot messages
    time.sleep(1)
    while ser.in_waiting:
        print(ser.readline().decode('utf-8', errors='ignore').strip())

    while True:
        # Get user input
        command = input("> ")
        if command == "exit":
            break

        # Send command with \r\n
        ser.write(f"{command}\r\n".encode('utf-8'))
        ser.flush()

        # Read responses for up to 0.5s to catch all output
        start_time = time.time()
        while time.time() - start_time < 0.5:
            if ser.in_waiting:
                response = ser.readline().decode('utf-8', errors='ignore').strip()
                if response:
                    print(f"ESP32: {response}")

except KeyboardInterrupt:
    print("\nExiting...")
finally:
    ser.close()
    print("Serial port closed.")