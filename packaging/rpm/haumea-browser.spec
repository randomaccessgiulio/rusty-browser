Name:           haumea-browser
Version:        0.3.0
Release:        1%{?dist}
Summary:        Minimal desktop web browser written in Rust
License:        LicenseRef-Unknown
URL:            https://github.com/randomaccessgiulio/haumea-browser
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc
BuildRequires:  libgtk-3.so.0()(64bit)
BuildRequires:  libwebkit2gtk-4.1.so.0()(64bit)
Requires:       curl
Obsoletes:      rusty-browser < 0.3.0
Provides:       rusty-browser

%description
Haumea Browser is a minimal GTK desktop browser written in Rust and powered by
WebKitGTK. It supports modern web pages, JavaScript, and temporary sessions.

%prep
%setup -q

%build
cargo build --release --offline

%install
install -D -m 0755 target/release/haumea-browser \
    %{buildroot}%{_bindir}/haumea-browser
install -D -m 0644 packaging/haumea-browser.desktop \
    %{buildroot}%{_datadir}/applications/haumea-browser.desktop
install -D -m 0644 assets/haumea-browser.svg \
    %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/haumea-browser.svg
install -D -m 0644 README.md \
    %{buildroot}%{_docdir}/%{name}/README.md
install -m 0644 CHANGELOG.md CREDITS.md \
    %{buildroot}%{_docdir}/%{name}/

%files
%{_bindir}/haumea-browser
%{_datadir}/applications/haumea-browser.desktop
%{_datadir}/icons/hicolor/scalable/apps/haumea-browser.svg
%doc %{_docdir}/%{name}/README.md
%doc %{_docdir}/%{name}/CHANGELOG.md
%doc %{_docdir}/%{name}/CREDITS.md

%changelog
* Wed Dec 16 2026 Giulio <itsgiuliooo@users.noreply.github.com> - 0.3.0-1
- Rename the project to Haumea Browser and preserve Rusty Browser settings
