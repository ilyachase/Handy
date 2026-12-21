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
    return id;
}

int handy_muted(AudioDeviceID id) {
    AudioObjectPropertyAddress mute = {
        kAudioDevicePropertyMute, kAudioDevicePropertyScopeOutput, 0
    };
    UInt32 muted = 0;
    UInt32 size = sizeof(muted);
    if (!AudioObjectHasProperty(id, &mute)) return 0;
    if (AudioObjectGetPropertyData(id, &mute, 0, NULL, &size, &muted) != noErr)
        return -1;
    return muted != 0;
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
