import serial
import time

# Open the port identified in your dmesg
ser = serial.Serial('/dev/ttyACM0', 115200)

while True:
    with open("/proc/diskstats", "r") as f:
        # Example logic: monitor change in sector counts
        # This is a placeholder for your actual monitoring logic
        stats = f.read()
        
    # Send signal to ESP32
    ser.write(b'1') 
    time.sleep(0.1)
