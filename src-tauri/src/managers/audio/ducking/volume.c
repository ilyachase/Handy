#include <CoreAudio/CoreAudio.h>
#include <AudioToolbox/AudioToolbox.h>

static const AudioObjectPropertyAddress volume = {
    kAudioHardwareServiceDeviceProperty_VirtualMainVolume,
    kAudioDevicePropertyScopeOutput, 0
};

AudioDeviceID handy_output(void) {
    AudioObjectPropertyAddress address = {
        kAudioHardwarePropertyDefaultOutputDevice, kAudioObjectPropertyScopeGlobal, 0
    };
    AudioDeviceID id = kAudioObjectUnknown;
    UInt32 size = sizeof(id);
    if (AudioObjectGetPropertyData(kAudioObjectSystemObject, &address, 0, NULL,
                                   &size, &id) != noErr) return kAudioObjectUnknown;
    AudioObjectPropertyAddress mute = {
        kAudioDevicePropertyMute, kAudioDevicePropertyScopeOutput, 0
    };
    UInt32 muted = 0;
    size = sizeof(muted);
    if (AudioObjectHasProperty(id, &mute) &&
        (AudioObjectGetPropertyData(id, &mute, 0, NULL, &size, &muted) != noErr ||
         muted)) return kAudioObjectUnknown;
    return id;
}

Float32 handy_level(AudioDeviceID id) {
    Float32 level;
    UInt32 size = sizeof(level);
    if (AudioObjectGetPropertyData(id, &volume, 0, NULL, &size, &level) != noErr)
        return -1;
    return level;
}

OSStatus handy_set_level(AudioDeviceID id, Float32 level) {
    return AudioObjectSetPropertyData(id, &volume, 0, NULL, sizeof(level), &level);
}
