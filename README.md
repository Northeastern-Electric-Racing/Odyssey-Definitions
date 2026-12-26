# CANGEN
> Definition of all CAN messages to be sent across the car with [Calypso]() to generate code to encode, decode, and simulate

Previously located in Embedded-Base.

## Adding Messages

To have a CAN message recognized by Calypso, you will need to add to the existing JSON spec files. If you are beginning a new project, create a new .json file for that project. Otherwise, add to one of the existing files.

Each file is comprised of a list of CAN Messages, which hold their own lists of NetFields and CANPoints. CANPoints are raw bits that are sent with a CAN Message, and NetFields correlate CANPoints to names and units so that they can be made sense of in Argos or MQTTUI.


## JSON Spec.


### Decodable Messages
For example:
```json 
[
  {
    "id": "0x80",
    "desc": "A quick description goes here",
    "fields": [
      {
        "name": "The/Topic/Name",
        "unit": "unit_here",
        "value": 1
      },
      {
        ...
      }
    ],
    "points": [
      {
        "size": 8,
      },
      {
        ...
      }
    ],
  }
  ,
  {
    ...
  }
]
```


### Structure 

JSON files should be structured according to a strict hierarchy of:
1. Message objects (in a list)
2. NetField objects (in a list within a Message object)
3. CANPoint objects (in a list within a Message object)


#### Message

At the root of any spec-compliant JSON file is a list of Message objects. Each Message object has the following members:
- `id`, a hexadecimal string of the CAN ID (extended CAN supported and default)
- `desc`, string representing a quick descroption of the CAN message.  Note that if it contains the word "overflow", it will be used as the overflow detection broadcast for said node.  See the code-gen folder for details.
- `points`, a list of CAN Points being sent from the Message
- `fields`, a list of MQTT messages being sent from the Message
- `is_ext`, boolean representing whether the CAN ID is extended or standard (`false` by default).  This is required to be correct for encodable CAN messages no matter the ID size.  For decode-only CAN messages this can be omitted.  In the case of CGEN, any messages greater than 2^11 will be sent as extended IDs, and lower than 2^11 as standard IDs.

Occassionally you may want Calypso to also send a message on the CAN network. Use the above fields, with these modifications/additions to treat the Message as an Encodable Message:
- `key`, string representing the key to index the Encodable Message to, e.g. it would be sent to Calypso on `"NER_CMD/{key}/REQ"` 
It is recommended that the decoding of the message be done to the topic `"CMD_STATE/{key}/{field_name}"` (published as `"NER_DATA/CMD_STATE/{key}/{field_name}"`). Note decoding works exactly the same with these messages, so serves as an accurate representation of what Calypso is current sending out to the car.
- `bidir_mode`, string specifying which bidirectionality functional profile the message uses (`broadcast` by default). Options:
  - `broadcast`: The message is sent on a loop of about one second with the most recent value, or the default value (see below).  Default value is required.
  - `oneshot`: The message is sent once instantaneously upon reception of a setting.  There are no default values used. 

#### NetField

Within the `fields` member of a Message object, there is a list of NetField objects. Think 1 MQTT Topic per NetField. Each NetField has the following members:
- `name`, string of the message topic name, e.g. `The/Topic/Name`. Going 3 levels of slashes is usually preferred, don't put trailing slashes.  The first level (in the above case `The`, is the name of the node sending the can message).
  - To embed live Point values in `name`, include point indices (from 1) in the name. Ex. `"Hello/{1}/World/{2}/Status"`
- `unit`, string of the unit of the data, e.g. `mph`
- `doc`, a short string with a human readable info about the topic
- `desc` (optional), longer warnings and notes about a topic
- `value`, the index of the single Point to be sent with the Field. **Note that Points are indexed by 1, and out-of-bounds indices will cause build failure**. If multiple Points should be published (e.g. x/y/z axes), make a separate NetField for each, e.g. `IMU/Accel/X`, `IMU/Accel/Y`, `IMU/Accel/Z`


#### Point

Within the `points` member of a NetField object, there is a list of Point objects. A Point object represents one set of bits in a CAN message. This separates CAN decoding logic from MQTT encoding information. Each Point has the following members:
- `size`, an integer representing the size to be read in bits
- `name` (optional), a one word name for the datapoint, used in generation 
- `c_type` (optional), the c type for the datapoint, used in generation
- `parse` (optional), boolean representing whether or not this field should be parsed (if `false`, it is literally skipped). Best used for byte-alignment padding
- `signed` (optional), boolean representing whether or not the number is signed in two's complement form (`false` by default) 
- `endianness` (optional), string representing the byte endianness of the bits being read, either `"big"` or `"little"` (`"big"` by default)
- `format` (optional), string representing the format of the bits (e.g. `divide100`) (blank by default)
  - Use an existing formatter if possible.  To create a new one, add it to the `impl FormatData` block in `Calypso/src/data.rs`.  Name it what it does if it could be reused by unrelated functions (ex. divide by 100 --> `divide100`) or if its very obscure use whats its used for (ex. multiply by 0029 in IMU datasheet --> `acceleration`). Include `_d` and `_e` implementations for decoding and encoding, respectively
- `default_value` (optional, only for Encodable Messages), float representing the default value to be sent before a command is received or when an empty command is received. This is ignored when decoding the Point, and ignored if using bidirectionality profile `oneshot` (`0` by default) 
- `ieee754_f32` (optional), boolean indicating if the bits in the Point should be interpreted as an IEEE754 32-bit float. **Be sure to endian swap the float before sending!!** (`false` by default)
- `sim` (optional), the simulation mode for the Point. See below
- `type` (optional), either `float` or `int` whether to store the value in the telemetry as a 32 bit float or 32 bit signed integer.  Note that **when using fields larger than 16 bits unsigned ** (i.e. a 32 bit unsigned integer) you should be aware that if the value reaches max 32 signed integer it will clamp.  To achieve larger numeric values, use a float at the cost of precision.  (`float` by default)

#### Sim
Within the `sim` member of a CANPoint object, there is a single sim object.  This object is one of two types, either `sweep` or `enum`.  However these types are implied, not written in the JSON, just use them correctly!

`sweep`: sweep a certain range of values
- `min`, float, the minium value to emit
- `max`, float, the maximum value to emit
- `inc_min`, float, the minimum increment
- `inc_max`, float, the maximum increment
- `round`, bool, whether to round values to a whole number (more precise rounding is not supported) (default: false)

**or**  
`enum`: choose from a certain list of values
- `options`, list[[`value`, `freq`]...], a list containing lists of length two.  Each inner list's first item is the value to be emitted, and the second item is the probability the item should be emitted.  **These probabilities must add to 1, or they won't be obeyed.**

## Spec Rules

**Many of the above requirements will be enforced on-push for Embedded-Base. This will make bad spec fail to build!**

Messages should follow these rules:
- Descriptions should contain only letters and whitespace (`_` is allowed)
- Message totals should be byte aligned, meaning that the total number of bits in a Message should be a power of 2. If your message doesn't add up to this as you've written it, use a padding CANPoint, and specify the `parse` field as `false`.  Then no NetField is needed
- Wherever possible, bit-wise decoding and byte-wise decoding should happen in seperate bytes to avoid confusion. Ex. If there are 5 messages of size one (booleans), add a 3 bit filler before adding a 16 bit number
- Make the topic of an Encodable CAN Message be `"CMD_STATE/{key}/{field_name}"`

Fields should follow these rules:
- To correlate a CAN Point with a NetField, specify the index of the point (**indexed from one (1)**) in the Field's `value` member. Each NetField carries exactly one Point
- To emplace the value of a CAN Point in the `name` of a NetField at runtime (i.e. in-topic naming), enclose the relevant point in curly braces in the name. Ex. `"name": "Hello/{1}/World/{2}/Status"`
- The Point referenced by the `value` member should not be out-of-bounds. Ex. if the Message contains 3 points, the only valid `value`s would be 1, 2, or 3
- The above also goes for possible indices in the `name` field  

Points should follow these rules:
- Most significant bit should be the leftmost bit in each byte of data
- Points of less than 8 bits' endianness should not be specified and will not do anything
- Little endian points should be byte aligned.
- **Signed integer CANPoints (not IEEE floats) must be 8,16,or 32 bits and byte aligned!**
- **Messages containing any little endian points must be completely byte aligned for C GEN!**
- Maximum size of a sent message (default, aka `"parse": true`), is 32 bits
- Unsent points (`"parse": false`) should only contain the `size` parameter
- Sim enum frequencies must add up to 1 or they will not be respected.
- IEEE754 Float Points must be 32 bits and of type float

In general, use previous examples for most things.

**Note:** Single bit messages are memcpy-ed wrong by default, you may need to use `reverse_bits` in `c_utils.h`
**Note:** Please use big endian whenever possible, as that is the standard at which our MC, Charger Box, etc. expect it.  Use `endian_swap` in `c_utils.h`

### Definition files

Calypso contains helpful CLI utilities for interacting with the JSON:

- `nerdbc` - Converts most of the DBC format to a JSON file
- `to_json_schema` - Prints a JSON schema definition file from the defined types

### Formatting

The script format.sh will format the files in place.  It requires moreutils and jq in addition to normal posix applications. 


## Changing the specification

Work must be done in both Calypso and here.

1. In `definition-rs`, edit `lib.rs` to show the new types.
2. In here, migrate the JSON files to suite your needs.
3. Optionally, migrate the code-gen files appropriately
4. Fix any compile errors in Calypso when the submodule is updated

## Code gen

This generates C code for CAN bus nodes.

To generate code, use the NER environment from Embedded-Base.  The Jinja2 templates allow us to create .c and .h files by reading in the JSON specification files.  In each compliant repository, there is a cangen.sh file which triggers this repository script under the submodule.

### Generation modes

There are two generation modes.  If a message contains all big endian numerics that may or may not be byte aligned, bitstream.h from Embedded-Base is used.  If ANY little endian points are present, then the typedef struct paradigm is utilized. The overflow detection code is not implemented in the struct format.  The function arguments should be identical for both generation modes.  Generation modes are choosen per CAN message.
